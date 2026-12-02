use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use blossom_application::plugin::{CredentialKind, PluginKind};
use blossom_domain::logo::Logo;
use blossom_harness::catalog::{Listed, listed};
use blossom_harness::{BunPackage, breaches, bun_package, kind, module};
use blossom_infrastructure::catalog::{KEYS, LOWEST_SEQUENCE, digest};
use blossom_protocol::catalog::{
    CatalogAdapter, CatalogCommand, CatalogEntry, CatalogIndex, CatalogKind, Revocation,
};
use blossom_protocol::logo;
use blossom_protocol::plugin::{self, CredentialPermission};

use crate::assembly::assemble;
use crate::layout::Layout;
use crate::packaging::{Packaged, candidates, package};
use crate::record;
use crate::summary::summary;

const BATTERY_TEST: &str = "it_keeps_the_rules_every_plugin_keeps";
const BUILD_SCRIPT: &str = "build";
const TEST_SCRIPT: &str = "test";

pub(crate) struct Built {
    pub(crate) identifier: String,
    pub(crate) version: String,
    pub(crate) kind: PluginKind,
    pub(crate) module: Vec<u8>,
}

struct Gathered {
    entries: Vec<CatalogEntry>,
    built: Vec<Built>,
    packages: Vec<Packaged>,
}

pub(crate) enum Outcome {
    Changed(Vec<String>),
    Unchanged(u64),
}

pub(crate) fn build(layout: &Layout) -> Result<Outcome, Vec<String>> {
    let commit = clean_commit(&layout.repository()).map_err(|problem| vec![problem])?;
    let (previous, revoked) = published(layout)?;
    let gathered = gathered(layout, true)?;
    let index = assemble(
        gathered.entries,
        adapters(&gathered.packages),
        previous.as_ref(),
        revoked,
        commit,
    )?;
    if let Some(previous) = previous
        .as_ref()
        .filter(|previous| is_unchanged(previous, &index))
    {
        remove(&layout.public()).map_err(|problem| vec![problem])?;
        return Ok(Outcome::Unchanged(previous.sequence));
    }
    write(layout, &index, &gathered.built, &gathered.packages).map_err(|problem| vec![problem])?;
    Ok(Outcome::Changed(summary(previous.as_ref(), &index)))
}

pub(crate) fn check(layout: &Layout) -> Result<Vec<String>, Vec<String>> {
    let commit =
        git(&layout.repository(), &["rev-parse", "HEAD"]).map_err(|problem| vec![problem])?;
    let (previous, revoked) = published(layout)?;
    let gathered = gathered(layout, false)?;
    let index = assemble(
        gathered.entries,
        adapters(&gathered.packages),
        previous.as_ref(),
        revoked,
        commit,
    )?;
    Ok(summary(previous.as_ref(), &index))
}

pub(crate) fn is_unchanged(previous: &CatalogIndex, index: &CatalogIndex) -> bool {
    previous.catalog_version == index.catalog_version
        && previous.plugins == index.plugins
        && previous.adapters == index.adapters
        && previous.revoked == index.revoked
}

fn published(layout: &Layout) -> Result<(Option<CatalogIndex>, Vec<Revocation>), Vec<String>> {
    let previous = record::previous(layout, &KEYS)
        .and_then(|previous| record::continues(previous, LOWEST_SEQUENCE))
        .map_err(|problem| vec![problem])?;
    let revoked = record::revoked(layout).map_err(|problem| vec![problem])?;
    Ok((previous, revoked))
}

fn gathered(layout: &Layout, should_test: bool) -> Result<Gathered, Vec<String>> {
    let mut entries = Vec::new();
    let mut built = Vec::new();
    let mut problems = Vec::new();
    for plugin in listed() {
        let package = plugin.entry.package.clone();
        let bun = bun_package(&package);
        if let Some(bun) = &bun
            && !runs(&bun.folder, BUILD_SCRIPT)
        {
            problems.push(format!("{package} did not build"));
            continue;
        }
        let module = module(&package);
        let kind = kind(&package);
        if should_test {
            let breaches = breaches(&package);
            if !breaches.is_empty() {
                let listed: Vec<String> = breaches.iter().map(ToString::to_string).collect();
                problems.push(format!(
                    "{package} breaks the rules every plugin keeps:\n{}",
                    listed.join("\n")
                ));
                continue;
            }
            let tested = match &bun {
                Some(bun) => passes_its_script(bun, &module),
                None => passes_its_tests(&layout.repository(), &package),
            };
            if let Err(problem) = tested {
                problems.push(format!("{package}: {problem}"));
                continue;
            }
        }
        entries.push(entry(&plugin, kind, &module));
        built.push(Built {
            identifier: plugin.entry.identifier.clone(),
            version: plugin.version.clone(),
            kind,
            module,
        });
    }
    let mut packages = Vec::new();
    for candidate in candidates(&layout.repository()).map_err(|problem| vec![problem])? {
        match package(&candidate, should_test) {
            Ok(packaged) => packages.push(packaged),
            Err(problem) => problems.push(format!("adapters/{}: {problem}", candidate.identifier)),
        }
    }
    match problems.is_empty() {
        true => Ok(Gathered {
            entries,
            built,
            packages,
        }),
        false => Err(problems),
    }
}

fn adapters(packages: &[Packaged]) -> Vec<CatalogAdapter> {
    packages
        .iter()
        .map(|packaged| packaged.entry.clone())
        .collect()
}

pub(crate) fn write(
    layout: &Layout,
    index: &CatalogIndex,
    built: &[Built],
    packages: &[Packaged],
) -> Result<(), String> {
    let failed = |error: std::io::Error| error.to_string();
    remove(&layout.public())?;
    fs::create_dir_all(layout.modules()).map_err(failed)?;
    let text = serde_json::to_string_pretty(index).map_err(|error| error.to_string())?;
    fs::write(layout.index(), format!("{text}\n")).map_err(failed)?;
    for module in built {
        let path = layout.module(&module.identifier, &module.version, module.kind);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(failed)?;
        }
        fs::write(path, &module.module).map_err(failed)?;
    }
    for packaged in packages {
        let folder = layout.package(&packaged.entry.identifier, &packaged.entry.version);
        for file in &packaged.files {
            let path = folder.join(&file.path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(failed)?;
            }
            fs::write(path, &file.content).map_err(failed)?;
        }
    }
    Ok(())
}

fn remove(folder: &Path) -> Result<(), String> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.to_string()),
        _ => Ok(()),
    }
}

fn entry(plugin: &Listed, kind: PluginKind, module: &[u8]) -> CatalogEntry {
    let listed = &plugin.entry;
    CatalogEntry {
        identifier: listed.identifier.clone(),
        version: plugin.version.clone(),
        kind: match kind {
            PluginKind::Module => CatalogKind::Module,
            PluginKind::Script => CatalogKind::Script,
        },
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
        alerts: listed.alerts,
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

fn passes_its_tests(repository: &Path, package: &str) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let passed = Command::new(cargo)
        .args([
            "test",
            "--package",
            package,
            "--",
            "--skip",
            BATTERY_TEST,
            "--test-threads=1",
        ])
        .current_dir(repository)
        .status()
        .is_ok_and(|status| status.success());
    match passed {
        true => Ok(()),
        false => Err("its tests fail".to_owned()),
    }
}

fn passes_its_script(bun: &BunPackage, module: &[u8]) -> Result<(), String> {
    if !runs(&bun.folder, TEST_SCRIPT) {
        return Err("its tests fail".to_owned());
    }
    match fs::read(&bun.module).ok().as_deref() == Some(module) {
        true => Ok(()),
        false => Err(format!(
            "{} is not the same after its tests built it again",
            bun.module.display()
        )),
    }
}

pub(crate) fn runs(folder: &Path, script: &str) -> bool {
    Command::new("bun")
        .args(["run", script])
        .current_dir(folder)
        .status()
        .is_ok_and(|status| status.success())
}
