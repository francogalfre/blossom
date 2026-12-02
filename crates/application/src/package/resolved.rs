use super::{HookTemplate, PackageIdentifier, PackageOrigin, PackageTool, PackageVersion};
use crate::configuration::AdapterCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPackage {
    pub identifier: PackageIdentifier,
    pub version: PackageVersion,
    pub origin: PackageOrigin,
    pub display_name: String,
    pub tool: PackageTool,
    pub digest: String,
    pub command: AdapterCommand,
    pub hooks: Vec<HookTemplate>,
}
