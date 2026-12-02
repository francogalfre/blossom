use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::package::{PackageFile, PackageIdentifier, ResolvedPackage};
use blossom_protocol::catalog::{CatalogAdapter, CatalogHook, CatalogKind, CatalogTool};
use serde_json::Value;

use crate::building::runs;

const ADAPTERS: &str = "adapters";
const PACKAGE: &str = "package.json";
const BUILT: &str = "build";
const BUILD_SCRIPT: &str = "build";
const TEST_SCRIPT: &str = "test";

pub(crate) struct Candidate {
    pub(crate) identifier: String,
    pub(crate) version: String,
    pub(crate) folder: PathBuf,
    pub(crate) description: String,
}

pub(crate) struct Packaged {
    pub(crate) entry: CatalogAdapter,
    pub(crate) files: Vec<PackageFile>,
}

pub(crate) fn candidates(repository: &Path) -> Result<Vec<Candidate>, String> {
    let folder = repository.join(ADAPTERS);
    let mut names: Vec<String> = fs::read_dir(&folder)
        .map_err(|error| format!("{}: {error}", folder.display()))?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .collect();
    names.sort();
    let mut candidates = Vec::new();
    for name in names {
        let manifest = folder.join(&name).join(PACKAGE);
        let Ok(text) = fs::read_to_string(&manifest) else {
            continue;
        };
        let package: Value = serde_json::from_str(&text)
            .map_err(|error| format!("{}: {error}", manifest.display()))?;
        if package.pointer("/blossom/adapter").is_none() {
            continue;
        }
        let description = package
            .get("description")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                format!(
                    "{} has no description, which the catalog shows",
                    manifest.display()
                )
            })?;
        let version = package
            .get("version")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{} has no version", manifest.display()))?;
        candidates.push(Candidate {
            identifier: name.clone(),
            version: version.to_owned(),
            folder: folder.join(&name),
            description: description.to_owned(),
        });
    }
    Ok(candidates)
}

pub(crate) fn package(candidate: &Candidate, should_test: bool) -> Result<Packaged, String> {
    let built = built(candidate)?;
    if should_test {
        if !runs(&candidate.folder, TEST_SCRIPT) {
            return Err("its tests fail".to_owned());
        }
        let again = built_files(candidate)?;
        if again.1 != built.1 {
            return Err(format!(
                "{} is not the same when it is built again",
                candidate.folder.join(BUILT).display()
            ));
        }
    }
    Ok(Packaged {
        entry: entry(&built.0, &built.1, &candidate.description),
        files: built.1,
    })
}

pub(crate) fn entry(
    package: &ResolvedPackage,
    files: &[PackageFile],
    description: &str,
) -> CatalogAdapter {
    CatalogAdapter {
        identifier: package.identifier.0.clone(),
        version: package.version.to_string(),
        kind: CatalogKind::Adapter,
        display_name: package.display_name.clone(),
        description: description.to_owned(),
        tool: CatalogTool {
            display_name: package.tool.display_name.clone(),
            program: package.tool.program.clone(),
        },
        size: files
            .iter()
            .map(|file| u64::try_from(file.content.len()).unwrap_or(u64::MAX))
            .fold(0, u64::saturating_add),
        sha256: package.digest.clone(),
        hooks: package
            .hooks
            .iter()
            .map(|hook| CatalogHook {
                target: hook.target.display().to_string(),
                sha256: hook.digest.clone(),
            })
            .collect(),
        passed: true,
    }
}

fn built(candidate: &Candidate) -> Result<(ResolvedPackage, Vec<PackageFile>), String> {
    let packaged = built_files(candidate)?;
    if packaged.0.identifier.0 != candidate.identifier {
        return Err(format!(
            "it builds the package `{}`, not one named after its folder",
            packaged.0.identifier.0
        ));
    }
    Ok(packaged)
}

fn built_files(candidate: &Candidate) -> Result<(ResolvedPackage, Vec<PackageFile>), String> {
    if !runs(&candidate.folder, BUILD_SCRIPT) {
        return Err("it did not build".to_owned());
    }
    let folder = candidate.folder.join(BUILT);
    let identifier = PackageIdentifier(candidate.identifier.clone());
    blossom_infrastructure::package::packaged(&folder, &identifier)
        .ok_or_else(|| format!("{} is not a package Blossom can read", folder.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    use blossom_harness::TemporaryFolder;

    #[test]
    fn only_an_adapter_that_declares_its_package_is_published_and_the_mock_never_is() {
        let repository = TemporaryFolder::new("catalog-candidates");
        let adapters = repository.path().join(ADAPTERS);
        for (name, package) in [
            (
                "claude",
                r#"{ "name": "@blossom/claude", "version": "0.1.0", "description": "Shows the sessions of Claude Code.", "blossom": { "adapter": {} } }"#,
            ),
            ("mock", r#"{ "name": "@blossom/mock" }"#),
        ] {
            fs::create_dir_all(adapters.join(name)).unwrap();
            fs::write(adapters.join(name).join(PACKAGE), package).unwrap();
        }

        let names: Vec<String> = candidates(repository.path())
            .unwrap()
            .into_iter()
            .map(|candidate| candidate.identifier)
            .collect();
        assert_eq!(names, ["claude"]);

        let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ours: Vec<String> = candidates(&ours)
            .unwrap()
            .into_iter()
            .map(|candidate| candidate.identifier)
            .collect();
        assert!(!ours.contains(&"mock".to_owned()), "{ours:?}");
    }
}
