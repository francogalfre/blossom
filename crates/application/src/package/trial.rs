use std::path::Path;

use super::{PackageIdentifier, PackageVersion, ResolvedPackage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trial {
    pub identifier: PackageIdentifier,
    pub version: PackageVersion,
    pub previous: Option<PackageVersion>,
    pub has_other_hooks: bool,
}

impl Trial {
    pub fn between(tried: &ResolvedPackage, previous: Option<&ResolvedPackage>) -> Self {
        Self {
            identifier: tried.identifier.clone(),
            version: tried.version,
            previous: previous.map(|previous| previous.version),
            has_other_hooks: previous.is_some_and(|previous| hooks(previous) != hooks(tried)),
        }
    }
}

fn hooks(package: &ResolvedPackage) -> Vec<(&Path, &str)> {
    let mut hooks: Vec<(&Path, &str)> = package
        .hooks
        .iter()
        .map(|hook| (hook.target.as_path(), hook.digest.as_str()))
        .collect();
    hooks.sort_unstable();
    hooks
}
