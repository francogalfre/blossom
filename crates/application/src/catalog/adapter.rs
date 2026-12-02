use std::collections::BTreeSet;

use super::CatalogHook;
use crate::package::{PackageIdentifier, PackageTool, PackageVersion, ResolvedPackage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogAdapter {
    pub identifier: PackageIdentifier,
    pub version: PackageVersion,
    pub display_name: String,
    pub description: String,
    pub tool: PackageTool,
    pub size: u64,
    pub digest: String,
    pub hooks: Vec<CatalogHook>,
    pub has_passed: bool,
}

impl CatalogAdapter {
    pub fn admits(&self, package: &ResolvedPackage) -> Result<(), String> {
        if package.digest != self.digest {
            return Err("its manifest is not the one its entry names".to_owned());
        }
        if package.identifier != self.identifier {
            return Err(format!(
                "it calls itself `{}`, and its entry `{}`",
                package.identifier.0, self.identifier.0
            ));
        }
        if package.version != self.version {
            return Err(format!(
                "it is version {}, and its entry {}",
                package.version, self.version
            ));
        }
        if package.display_name != self.display_name {
            return Err(format!(
                "it is named `{}`, and its entry `{}`",
                package.display_name, self.display_name
            ));
        }
        if package.tool != self.tool {
            return Err(format!(
                "it serves `{}`, and its entry `{}`",
                package.tool.display_name, self.tool.display_name
            ));
        }
        let hooks: BTreeSet<CatalogHook> = package
            .hooks
            .iter()
            .map(|hook| CatalogHook {
                target: hook.target.clone(),
                digest: hook.digest.clone(),
            })
            .collect();
        let listed: BTreeSet<CatalogHook> = self.hooks.iter().cloned().collect();
        if let Some(unlisted) = hooks.difference(&listed).next() {
            return Err(format!(
                "it brings hooks for `{}` that its entry does not list",
                unlisted.target.display()
            ));
        }
        if hooks != listed || package.hooks.len() != self.hooks.len() {
            return Err("it brings fewer hooks than its entry lists".to_owned());
        }
        Ok(())
    }

    pub fn has_other_hooks_than(&self, package: &ResolvedPackage) -> bool {
        let installed: BTreeSet<(&std::path::Path, &str)> = package
            .hooks
            .iter()
            .map(|hook| (hook.target.as_path(), hook.digest.as_str()))
            .collect();
        let listed: BTreeSet<(&std::path::Path, &str)> = self
            .hooks
            .iter()
            .map(|hook| (hook.target.as_path(), hook.digest.as_str()))
            .collect();
        installed != listed
    }
}
