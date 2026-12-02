use blossom_application::catalog::{
    Catalog, CatalogAdapter, CatalogEntry, CatalogFailure, Revocation,
};
use blossom_application::plugin::{
    Access, Command, CommandIdentifier, Contributions, Credential, CredentialKind, FolderName,
    PluginIdentifier, PluginKind, SettingKey,
};
use blossom_protocol::catalog::{
    self, CATALOG_VERSION, MAXIMUM_ADAPTER_COUNT, MAXIMUM_ENTRY_COUNT, MAXIMUM_LIST_LENGTH,
    MAXIMUM_REVOCATION_COUNT, MAXIMUM_VERSION_LENGTH,
};
use blossom_protocol::plugin::{self, MAXIMUM_TEXT_LENGTH};
use serde::Deserialize;

use super::adapter;
use super::digest::{DIGEST_LENGTH, digest};
use super::hexadecimal::is_hexadecimal;
use crate::logo::drawable;
use crate::plugin::file::largest;
use crate::plugin::files::is_under_home;
use crate::plugin::naming::is_identifier;
use crate::plugin::text::{
    MAXIMUM_DETAIL_LENGTH, flattened, is_command_identifier, is_folder_name, is_host_name,
    is_plain_line,
};

const COMMIT_LENGTH: usize = 40;
const VERSION_PARTS: usize = 3;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Versioned {
    catalog_version: u32,
}

pub(super) fn read(index: &[u8]) -> Result<Catalog, CatalogFailure> {
    let digest = digest(index);
    let versioned: Versioned = serde_json::from_slice(index).map_err(malformed)?;
    if versioned.catalog_version != CATALOG_VERSION {
        return Err(CatalogFailure::Malformed(format!(
            "it is version {} of the catalog, which this Blossom does not read",
            versioned.catalog_version
        )));
    }
    let index: catalog::CatalogIndex = serde_json::from_slice(index).map_err(malformed)?;
    checked(index, digest).map_err(CatalogFailure::Malformed)
}

pub fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    let is_a_number = |part: &&str| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (*part == "0" || !part.starts_with('0'))
    };
    parts.len() == VERSION_PARTS
        && parts.iter().all(is_a_number)
        && text.len() <= MAXIMUM_VERSION_LENGTH
}

fn malformed(error: serde_json::Error) -> CatalogFailure {
    CatalogFailure::Malformed(flattened(
        &format!("it cannot be read: {error}"),
        MAXIMUM_DETAIL_LENGTH,
    ))
}

fn checked(index: catalog::CatalogIndex, digest: String) -> Result<Catalog, String> {
    if index.sequence == 0 {
        return Err("its sequence is 0, and the first is 1".to_owned());
    }
    if !is_hexadecimal(&index.commit, COMMIT_LENGTH) {
        return Err("its commit is not 40 lowercase hexadecimal digits".to_owned());
    }
    if index.plugins.len() > MAXIMUM_ENTRY_COUNT {
        return Err(format!(
            "it lists {} plugins where {MAXIMUM_ENTRY_COUNT} fit",
            index.plugins.len()
        ));
    }
    if index.adapters.len() > MAXIMUM_ADAPTER_COUNT {
        return Err(format!(
            "it lists {} adapters where {MAXIMUM_ADAPTER_COUNT} fit",
            index.adapters.len()
        ));
    }
    if index.revoked.len() > MAXIMUM_REVOCATION_COUNT {
        return Err(format!(
            "it revokes {} modules where {MAXIMUM_REVOCATION_COUNT} fit",
            index.revoked.len()
        ));
    }
    let revoked = index
        .revoked
        .into_iter()
        .map(revocation)
        .collect::<Result<Vec<_>, _>>()?;
    let is_revoked = |digest: &str| revoked.iter().any(|revocation| revocation.digest == digest);
    let mut entries: Vec<CatalogEntry> = Vec::new();
    for listed in index.plugins {
        let entry = entry(listed)?;
        if entries
            .iter()
            .any(|known| known.identifier == entry.identifier)
        {
            return Err(format!("it lists `{}` twice", entry.identifier.0));
        }
        if is_revoked(&entry.digest) {
            return Err(format!(
                "it lists `{}` {}, which it revokes",
                entry.identifier.0, entry.version
            ));
        }
        entries.push(entry);
    }
    let mut adapters: Vec<CatalogAdapter> = Vec::new();
    for listed in index.adapters {
        let adapter = adapter::translated(listed)?;
        if adapters
            .iter()
            .any(|known| known.identifier == adapter.identifier)
        {
            return Err(format!(
                "it lists the adapter `{}` twice",
                adapter.identifier.0
            ));
        }
        if is_revoked(&adapter.digest) {
            return Err(format!(
                "it lists the adapter `{}` {}, which it revokes",
                adapter.identifier.0, adapter.version
            ));
        }
        adapters.push(adapter);
    }
    Ok(Catalog {
        sequence: index.sequence,
        digest,
        commit: index.commit,
        entries,
        adapters,
        revoked,
    })
}

fn entry(entry: catalog::CatalogEntry) -> Result<CatalogEntry, String> {
    let identifier = PluginIdentifier(identifier(entry.identifier)?);
    let name = identifier.0.clone();
    let version = version(entry.version)?;
    if !is_hexadecimal(&entry.sha256, DIGEST_LENGTH) {
        return Err(format!(
            "the sha256 of `{name}` is not 64 lowercase hexadecimal digits"
        ));
    }
    let kind = match entry.kind {
        catalog::CatalogKind::Module => PluginKind::Module,
        catalog::CatalogKind::Script => PluginKind::Script,
        catalog::CatalogKind::Adapter => {
            return Err(format!("`{name}` is an adapter, listed among the plugins"));
        }
    };
    let largest = largest(kind);
    if entry.size == 0 || entry.size > largest {
        return Err(format!(
            "the size of `{name}` is not between 1 and {largest} bytes"
        ));
    }
    let hosts = listed(entry.network, &name, "host", |host| is_host_name(host))?;
    let sends = listed(entry.sends, &name, "host it sends to", |host| {
        hosts.contains(host)
    })?;
    if entry.tokens.len() > MAXIMUM_LIST_LENGTH {
        return Err(format!(
            "`{name}` lists more than {MAXIMUM_LIST_LENGTH} tokens"
        ));
    }
    let mut credentials: Vec<Credential> = Vec::new();
    for token in entry.tokens {
        let is_new = !credentials.iter().any(|known| known.host == token.host);
        if !hosts.contains(&token.host) || !is_new {
            return Err(format!(
                "`{name}` names a token for `{}` that it may not",
                flattened(&token.host, MAXIMUM_TEXT_LENGTH)
            ));
        }
        credentials.push(Credential {
            host: token.host,
            kind: match token.kind {
                plugin::CredentialKind::Bearer => CredentialKind::Bearer,
                plugin::CredentialKind::Token => CredentialKind::Token,
                plugin::CredentialKind::Authorization => CredentialKind::Authorization,
                plugin::CredentialKind::ApiKey => CredentialKind::ApiKey,
            },
        });
    }
    let sends_with_token = listed(
        entry.sends_with_token,
        &name,
        "host it sends a token to",
        |host| {
            sends.contains(host)
                && credentials
                    .iter()
                    .any(|credential| &credential.host == host)
        },
    )?;
    let paths = listed(entry.files, &name, "path", |path| {
        is_plain_line(path, MAXIMUM_TEXT_LENGTH) && is_under_home(path)
    })?;
    let folders = listed(entry.folders, &name, "folder", |folder| {
        is_folder_name(folder)
    })?;
    let settings = listed(entry.settings, &name, "setting", |key| is_folder_name(key))?;
    let hidden = listed(entry.hidden, &name, "hidden path", |path| {
        is_plain_line(path, MAXIMUM_TEXT_LENGTH)
    })?;
    if entry.commands.len() > MAXIMUM_LIST_LENGTH {
        return Err(format!(
            "`{name}` has more than {MAXIMUM_LIST_LENGTH} commands"
        ));
    }
    let commands = entry
        .commands
        .into_iter()
        .map(|command| {
            if is_command_identifier(&command.identifier)
                && is_plain_line(&command.title, MAXIMUM_TEXT_LENGTH)
            {
                Ok(Command {
                    identifier: CommandIdentifier(command.identifier),
                    title: command.title,
                })
            } else {
                Err(format!("a command of `{name}` breaks the contract"))
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CatalogEntry {
        display_name: line(entry.display_name, &name, "name")?,
        description: line(entry.description, &name, "description")?,
        identifier,
        version,
        kind,
        logo: entry.logo.and_then(drawable),
        size: entry.size,
        digest: entry.sha256,
        asks: Access {
            hosts: hosts.into_iter().collect(),
            sends: sends.into_iter().collect(),
            paths: paths.into_iter().collect(),
            sends_with_credential: sends_with_token.into_iter().collect(),
            ..Access::default()
        },
        credentials,
        folders: folders.into_iter().map(FolderName).collect(),
        settings: settings.into_iter().map(SettingKey).collect(),
        hidden,
        contributions: Contributions {
            has_indicator: entry.indicator,
            commands,
            has_panel: entry.panel,
        },
        has_passed: entry.passed,
        asks_for_alerts: entry.alerts,
    })
}

fn revocation(revocation: catalog::Revocation) -> Result<Revocation, String> {
    if !is_hexadecimal(&revocation.sha256, DIGEST_LENGTH) {
        return Err("a revoked sha256 is not 64 lowercase hexadecimal digits".to_owned());
    }
    let identifier = identifier(revocation.identifier)?;
    let name = identifier.clone();
    Ok(Revocation {
        digest: revocation.sha256,
        version: version(revocation.version)?,
        reason: line(revocation.reason, &name, "reason of its revocation")?,
        identifier,
    })
}

pub(super) fn identifier(identifier: String) -> Result<String, String> {
    if is_identifier(&identifier) {
        Ok(identifier)
    } else {
        Err(format!(
            "it names `{}`, which is not lowercase words of letters and digits joined by hyphens",
            flattened(&identifier, MAXIMUM_TEXT_LENGTH)
        ))
    }
}

pub(super) fn version(version: String) -> Result<String, String> {
    if is_version(&version) {
        Ok(version)
    } else {
        Err(format!(
            "it names a version `{}`, which is not three whole numbers joined by dots",
            flattened(&version, MAXIMUM_TEXT_LENGTH)
        ))
    }
}

pub(super) fn line(text: String, name: &str, role: &str) -> Result<String, String> {
    if is_plain_line(&text, MAXIMUM_TEXT_LENGTH) {
        Ok(text)
    } else {
        Err(format!(
            "the {role} of `{name}` is not one line of plain text of {MAXIMUM_TEXT_LENGTH} characters at most"
        ))
    }
}

fn listed(
    values: Vec<String>,
    name: &str,
    role: &str,
    is_valid: impl Fn(&String) -> bool,
) -> Result<Vec<String>, String> {
    if values.len() > MAXIMUM_LIST_LENGTH {
        return Err(format!(
            "`{name}` lists more than {MAXIMUM_LIST_LENGTH} of what it asks for"
        ));
    }
    match values.iter().find(|value| !is_valid(value)) {
        Some(value) => Err(format!(
            "`{name}` names a {role} `{}` that it may not",
            flattened(value, MAXIMUM_TEXT_LENGTH)
        )),
        None => Ok(values),
    }
}
