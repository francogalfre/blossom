use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::catalog::Catalog;
use blossom_infrastructure::catalog::{digest, is_configured, read};

use crate::failure::said;
use crate::layout::Layout;
use crate::record;

pub(crate) fn verify(layout: &Layout, keys: &[&str]) -> Result<u64, Vec<String>> {
    if !is_configured(keys) {
        return Err(vec![
            "Blossom ships the marker in place of its public key: paste the public key in crates/infrastructure/src/catalog/keys.rs, build Blossom with it, and only then publish"
                .to_owned(),
        ]);
    }
    let index = read_file(&layout.index())?;
    let signature = read_file(&layout.signature())?;
    let catalog = read(&index, &signature, keys).map_err(|failure| {
        vec![format!(
            "Blossom would refuse apps/catalog/public: {}",
            said(&failure)
        )]
    })?;
    let mut problems = contents(layout, &catalog);
    match record::previous(layout, keys) {
        Ok(Some(previous)) => {
            let is_the_record = fs::read(layout.published_index()).ok() == Some(index.clone());
            if catalog.sequence < previous.sequence
                || (catalog.sequence == previous.sequence && !is_the_record)
            {
                problems.push(format!(
                    "its sequence is {}, and {} was already published",
                    catalog.sequence, previous.sequence
                ));
            }
            problems.extend(
                previous
                    .revoked
                    .iter()
                    .filter(|kept| {
                        !catalog
                            .revoked
                            .iter()
                            .any(|revocation| revocation.digest == kept.sha256)
                    })
                    .map(|dropped| {
                        format!(
                            "it no longer revokes {} {}",
                            dropped.identifier, dropped.version
                        )
                    }),
            );
        }
        Ok(None) => {}
        Err(problem) => problems.push(problem),
    }
    match problems.is_empty() {
        true => Ok(catalog.sequence),
        false => Err(problems),
    }
}

pub(crate) fn contents(layout: &Layout, catalog: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    let mut expected: BTreeSet<PathBuf> = BTreeSet::new();
    for entry in &catalog.entries {
        let path = layout.module(&entry.identifier.0, &entry.version, entry.kind);
        match fs::read(&path) {
            Ok(module)
                if u64::try_from(module.len()).ok() == Some(entry.size)
                    && digest(&module) == entry.digest => {}
            Ok(_) => problems.push(format!(
                "{} is not the module the index names",
                path.display()
            )),
            Err(error) => problems.push(format!("{}: {error}", path.display())),
        }
        expected.insert(path);
    }
    let found = files_under(&layout.modules());
    problems.extend(
        found
            .difference(&expected)
            .map(|extra| format!("{} is not named by the index", extra.display())),
    );
    let at_the_top: BTreeSet<PathBuf> = fs::read_dir(layout.public())
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    let allowed: BTreeSet<PathBuf> = [
        layout.index(),
        layout.signature(),
        layout.modules(),
        layout.published_configuration(),
    ]
    .into_iter()
    .collect();
    problems.extend(
        at_the_top
            .difference(&allowed)
            .map(|extra| format!("{} is not part of a catalog", extra.display())),
    );
    if fs::read(layout.published_configuration()).ok() != fs::read(layout.configuration()).ok() {
        problems.push("public/vercel.json is not apps/catalog/vercel.json".to_owned());
    }
    problems
}

fn read_file(path: &Path) -> Result<Vec<u8>, Vec<String>> {
    fs::read(path).map_err(|error| vec![format!("{}: {error}", path.display())])
}

fn files_under(folder: &Path) -> BTreeSet<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return BTreeSet::new();
    };
    entries
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            match entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                true => files_under(&path),
                false => BTreeSet::from([path]),
            }
        })
        .collect()
}
