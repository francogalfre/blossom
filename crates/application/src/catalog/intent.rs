use crate::package::PackageIdentifier;
use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogIntent {
    Browse,
    Add(PluginIdentifier),
    Install(PackageIdentifier),
}
