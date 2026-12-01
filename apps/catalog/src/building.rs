use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use blossom_application::plugin::CredentialKind;
use blossom_domain::logo::Logo;
use blossom_harness::catalog::{Listed, listed};
use blossom_harness::{breaches, module};
use blossom_infrastructure::catalog::{KEYS, digest};
use blossom_protocol::catalog::{CatalogCommand, CatalogEntry, CatalogIndex};
use blossom_protocol::logo;
use blossom_protocol::plugin::{self, CredentialPermission};

use crate::assembly::assemble;
use crate::layout::Layout;
use crate::record;

const BATTERY_TEST: &str = "it_keeps_the_rules_every_plugin_keeps";

pub(crate) struct Built {
    pub(crate) identifier: String,
    pub(crate) version: String,
    pub(crate) module: Vec<u8>,
}

pub(crate) fn build(layout: &Layout) -> Result<CatalogIndex, Vec<String>> {
    let commit = clean_commit(&layout.repository()).map_err(|problem| vec![problem])?;
    let previous = record::previous(layout, &KEYS).map_err(|problem| vec![problem])?;
    let revoked = record::revoked(layout).map_err(|problem| vec![problem])?;
    let mut entries = Vec::new();
    let mut built = Vec::new();
    let mut problems = Vec::new();
    for plugin in listed() {
        let package = plugin.entry.package.clone();
        let module = module(&package);
        let breaches = breaches(&package);
        if !breaches.is_empty() {
            let listed: Vec<String> = breaches.iter().map(ToString::to_string).collect();
            problems.push(format!(
                "{package} breaks the rules every plugin keeps:\n{}",
                listed.join("\n")
            ));
            continue;
        }
        if !passes_its_tests(&layout.repository(), &package) {
            problems.push(format!("the tests of {package} fail"));
            continue;
        }
        entries.push(entry(&plugin, &module));
        built.push(Built {
            identifier: plugin.entry.identifier.clone(),
            version: plugin.version.clone(),
            module,
        });
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let index = assemble(entries, previous.as_ref(), revoked, commit)?;
    write(layout, &index, &built).map_err(|problem| vec![problem])?;
    Ok(index)
}

pub(crate) fn write(layout: &Layout, index: &CatalogIndex, built: &[Built]) -> Result<(), String> {
    let failed = |error: std::io::Error| error.to_string();
    match fs::remove_dir_all(layout.public()) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(failed(error)),
        _ => {}
    }
    fs::create_dir_all(layout.modules()).map_err(failed)?;
    let text = serde_json::to_string_pretty(index).map_err(|error| error.to_string())?;
    fs::write(layout.index(), format!("{text}\n")).map_err(failed)?;
    for module in built {
        let path = layout.module(&module.identifier, &module.version);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(failed)?;
        }
        fs::write(path, &module.module).map_err(failed)?;
    }
    fs::copy(layout.configuration(), layout.published_configuration()).map_err(failed)?;
    Ok(())
}

fn entry(plugin: &Listed, module: &[u8]) -> CatalogEntry {
    let listed = &plugin.entry;
    CatalogEntry {
        identifier: listed.identifier.clone(),
        version: plugin.version.clone(),
        display_name: listed.display_name.clone(),
        description: listed.description.clone(),
        logo: plugin.description.logo.as_ref().map(|logo| match logo {
            Logo::Catalog(name) => logo::Logo::Catalog(name.clone()),
            Logo::Path(data) => logo::Logo::Path(data.clone()),
        }),
        size: u64::try_from(module.len()).unwrap_or(u64::MAX),
        sha256: digest(module),
        network: listed.network.clone(),
        sends: listed.sends.clone(),
        tokens: plugin
            .description
            .credentials
            .iter()
            .map(|credential| CredentialPermission {
                host: credential.host.clone(),
                kind: match credential.kind {
                    CredentialKind::Bearer => plugin::CredentialKind::Bearer,
                    CredentialKind::Token => plugin::CredentialKind::Token,
                    CredentialKind::Authorization => plugin::CredentialKind::Authorization,
                    CredentialKind::ApiKey => plugin::CredentialKind::ApiKey,
                },
            })
            .collect(),
        sends_with_token: listed.sends_with_token.clone(),
        files: listed.files.clone(),
        folders: listed.folders.clone(),
        settings: listed.settings.clone(),
        hidden: listed.hidden.clone(),
        indicator: listed.indicator,
        commands: listed
            .commands
            .iter()
            .map(|command| CatalogCommand {
                identifier: command.identifier.clone(),
                title: command.title.clone(),
            })
            .collect(),
        panel: listed.panel,
        passed: true,
    }
}

fn clean_commit(repository: &Path) -> Result<String, String> {
    let changes = git(repository, &["status", "--porcelain"])?;
    if !changes.is_empty() {
        return Err(
            "the checkout has changes that are not committed: the catalog is built only from a commit"
                .to_owned(),
        );
    }
    git(repository, &["rev-parse", "HEAD"])
}

fn git(repository: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(repository)
        .output()
        .map_err(|error| format!("git could not be started: {error}"))?;
    if !output.status.success() {
        return Err(format!("git {} failed", arguments.join(" ")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn passes_its_tests(repository: &Path, package: &str) -> bool {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    Command::new(cargo)
        .args(["test", "--package", package, "--", "--skip", BATTERY_TEST])
        .current_dir(repository)
        .status()
        .is_ok_and(|status| status.success())
}
