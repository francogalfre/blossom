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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_reads_as_its_identifier_and_its_arguments() {
        let source = AdapterSource::Package {
            identifier: PackageIdentifier("actions".to_owned()),
            arguments: vec!["you/app".to_owned(), "my site".to_owned()],
        };
        assert_eq!(source.line(), r#"actions you/app "my site""#);
    }
}
