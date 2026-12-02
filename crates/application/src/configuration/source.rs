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

impl AdapterSource {
    pub fn line(&self) -> String {
        match self {
            Self::Package {
                identifier,
                arguments,
            } => AdapterCommand {
                program: identifier.0.clone(),
                arguments: arguments.clone(),
            }
            .line(),
            Self::Command(command) => command.line(),
        }
    }
}
