use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use blossom_application::plugin::{CredentialKind, PluginKind};
use blossom_domain::logo::Logo;
use blossom_harness::catalog::{Listed, Located, located};
use blossom_harness::{BunPackage, breaches, bun_package, kind, module};
use blossom_infrastructure::catalog::{self, KEYS, LOWEST_SEQUENCE, digest};
use blossom_protocol::catalog::{
    CatalogAdapter, CatalogCommand, CatalogEntry, CatalogIndex, CatalogKind, Revocation,
};
use blossom_protocol::logo;
use blossom_protocol::plugin::{self, CredentialPermission};

use crate::assembly::assemble;
use crate::failure::said;
use crate::history;
use crate::keeping::keep;
use crate::layout::Layout;
use crate::packaging::{Packaged, candidates, package};
use crate::record;
use crate::site::Site;
use crate::summary::summary;
use crate::verifying::contents;

const BATTERY_TEST: &str = "it_keeps_the_rules_every_plugin_keeps";
const BUILD_SCRIPT: &str = "build";
const TEST_SCRIPT: &str = "test";
const PLUGINS: &str = "plugins";
const ADAPTERS: &str = "adapters";
const CRATE_MANIFEST: &str = "Cargo.toml";
const BUN_MANIFEST: &str = "package.json";

pub(crate) struct Built {
    pub(crate) identifier: String,
    pub(crate) version: String,
    pub(crate) kind: PluginKind,
    pub(crate) module: Vec<u8>,
}

#[derive(Default)]
struct Gathered {
    entries: Vec<CatalogEntry>,
    adapters: Vec<CatalogAdapter>,
    built: Vec<Built>,
    packages: Vec<Packaged>,
    kept_plugins: Vec<CatalogEntry>,
    kept_adapters: Vec<CatalogAdapter>,
}

pub(crate) enum Outcome {
    Changed(Vec<String>),
    Unchanged(u64),
}

pub(crate) fn build(layout: &Layout, site: &Site) -> Result<Outcome, Vec<String>> {
    let commit = history::clean_commit(&layout.repository()).map_err(|problem| vec![problem])?;
    let (previous, revoked) = published(layout, site)?;
    let gathered = gathered(layout, previous.as_ref(), true)?;
    let index = assemble(
        gathered.entries,
        gathered.adapters,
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
    keep(
        layout,
        site,
        &gathered.kept_plugins,
        &gathered.kept_adapters,
    )?;
    let written = fs::read(layout.index()).map_err(|error| vec![error.to_string()])?;
    let catalog = catalog::check(&written).map_err(|failure| vec![said(&failure)])?;
    let problems = contents(layout, &catalog);
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Outcome::Changed(summary(previous.as_ref(), &index)))
}

pub(crate) fn check(layout: &Layout, site: &Site) -> Result<Vec<String>, Vec<String>> {
    let commit = history::head(&layout.repository()).map_err(|problem| vec![problem])?;
    let (previous, revoked) = published(layout, site)?;
    let gathered = gathered(layout, previous.as_ref(), false)?;
    let index = assemble(
        gathered.entries,
        gathered.adapters,
        previous.as_ref(),
        revoked,
        commit,
    )?;
    let against = match &previous {
        Some(previous) => format!(
            "Checked against sequence {}, published at {site} from commit {}.",
            previous.sequence, previous.commit
        ),
        None => format!("Nothing is published at {site} yet: every plugin and adapter is new."),
    };
    Ok(std::iter::once(against)
        .chain(summary(previous.as_ref(), &index))
        .collect())
}

pub(crate) fn is_unchanged(previous: &CatalogIndex, index: &CatalogIndex) -> bool {
    previous.catalog_version == index.catalog_version
        && previous.plugins == index.plugins
        && previous.adapters == index.adapters
        && previous.revoked == index.revoked
}

fn published(
    layout: &Layout,
    site: &Site,
) -> Result<(Option<CatalogIndex>, Vec<Revocation>), Vec<String>> {
    let previous = record::previous(site, &KEYS)
        .and_then(|previous| record::continues(previous, LOWEST_SEQUENCE))
        .map_err(|problem| vec![problem])?;
    let revoked = record::revoked(layout).map_err(|problem| vec![problem])?;
    Ok((previous.map(|previous| previous.index), revoked))
}

fn gathered(
    layout: &Layout,
    previous: Option<&CatalogIndex>,
    should_test: bool,
) -> Result<Gathered, Vec<String>> {
    let repository = layout.repository();
    if let Some(previous) = previous {
        history::present(&repository, &previous.commit).map_err(|problem| vec![problem])?;
    }
    let mut gathered = Gathered::default();
    let mut problems = Vec::new();
    for plugin in located() {
        let kept = previous.and_then(|previous| {
            previous
                .plugins
                .iter()
                .find(|published| {
                    published.identifier == plugin.identifier && published.version == plugin.version
                })
                .map(|published| (previous, published))
        });
        if let Some((previous, published)) = kept {
            let folder = format!("{PLUGINS}/{}", plugin.identifier);
            let manifest = match repository.join(&folder).join(CRATE_MANIFEST).is_file() {
                true => CRATE_MANIFEST,
                false => BUN_MANIFEST,
            };
            problems.extend(history::unbumped(
                &repository,
                &previous.commit,
                &folder,
                &plugin.version,
                manifest,
            ));
            gathered.entries.push(published.clone());
            gathered.kept_plugins.push(published.clone());
            continue;
        }
        match built(&repository, &plugin, should_test) {
            Ok((entry, built)) => {
                gathered.entries.push(entry);
                gathered.built.push(built);
            }
            Err(problem) => problems.push(problem),
        }
    }
    for candidate in candidates(&repository).map_err(|problem| vec![problem])? {
        let kept = previous.and_then(|previous| {
            previous
                .adapters
                .iter()
                .find(|published| {
                    published.identifier == candidate.identifier
                        && published.version == candidate.version
                })
                .map(|published| (previous, published))
        });
        if let Some((previous, published)) = kept {
            problems.extend(history::unbumped(
                &repository,
                &previous.commit,
                &format!("{ADAPTERS}/{}", candidate.identifier),
                &candidate.version,
                BUN_MANIFEST,
            ));
            gathered.adapters.push(published.clone());
            gathered.kept_adapters.push(published.clone());
            continue;
        }
        match package(&candidate, should_test) {
            Ok(packaged) => {
                gathered.adapters.push(packaged.entry.clone());
                gathered.packages.push(packaged);
            }
            Err(problem) => problems.push(format!("adapters/{}: {problem}", candidate.identifier)),
        }
    }
    match problems.is_empty() {
        true => Ok(gathered),
        false => Err(problems),
    }
}

fn built(
    repository: &Path,
    plugin: &Located,
    should_test: bool,
) -> Result<(CatalogEntry, Built), String> {
    let package = plugin.package();
    let listed = plugin.listed();
    let bun = bun_package(package);
    if let Some(bun) = &bun
        && !runs(&bun.folder, BUILD_SCRIPT)
    {
        return Err(format!("{package} did not build"));
    }
    let module = module(package);
    let kind = kind(package);
    if should_test {
        let breaches = breaches(package);
        if !breaches.is_empty() {
            let listed: Vec<String> = breaches.iter().map(ToString::to_string).collect();
            return Err(format!(
                "{package} breaks the rules every plugin keeps:\n{}",
                listed.join("\n")
            ));
        }
        match &bun {
            Some(bun) => passes_its_script(bun, &module),
            None => passes_its_tests(repository, package),
        }
        .map_err(|problem| format!("{package}: {problem}"))?;
    }
    Ok((
        entry(&listed, &plugin.version, kind, &module),
        Built {
            identifier: plugin.identifier.clone(),
            version: plugin.version.clone(),
            kind,
            module,
        },
    ))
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

fn entry(plugin: &Listed, version: &str, kind: PluginKind, module: &[u8]) -> CatalogEntry {
    let listed = &plugin.entry;
    CatalogEntry {
        identifier: listed.identifier.clone(),
        version: version.to_owned(),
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
        files: listed.files.clone(),
        folders: listed.folders.clone(),
        settings: listed.settings.clone(),
        hidden: listed.hidden.clone(),
        alerts: Some(listed.alerts),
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
