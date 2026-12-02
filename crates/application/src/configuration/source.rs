use super::AdapterCommand;
use crate::package::PackageIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterSource {
    Package {
        identifier: PackageIdentifier,
        arguments: Vec<String>,
    },
    Command(AdapterCommand),
}
