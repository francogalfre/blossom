use std::path::Path;

use blossom_application::ports::{PluginDescription, PluginError, PluginHost};
use extism::{Manifest, PluginBuilder, Wasm};

use super::text::flattened;
use super::translation;

const DESCRIBE_EXPORT: &str = "describe";
const MAXIMUM_REASON_LENGTH: usize = 256;

pub struct ExtismPluginHost;

impl PluginHost for ExtismPluginHost {
    fn load(&self, module: &Path) -> Result<PluginDescription, PluginError> {
        let failure = |reason: String| PluginError {
            module: module.display().to_string(),
            reason,
        };

        let mut plugin = PluginBuilder::new(Manifest::new([Wasm::file(module)]))
            .with_cache_disabled()
            .build()
            .map_err(|error| failure(plain(&error)))?;
        let manifest = plugin
            .call::<(), &[u8]>(DESCRIBE_EXPORT, ())
            .map_err(|error| failure(plain(&error)))?;

        translation::read(manifest).map_err(failure)
    }
}

fn plain(error: &extism::Error) -> String {
    flattened(&format!("{error:#}"), MAXIMUM_REASON_LENGTH)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use blossom_application::plugin::{Command, CommandIdentifier, Contributions};
    use blossom_domain::logo::Logo;

    use super::super::fixture;
    use super::super::text::is_plain_line;
    use super::*;

    #[test]
    fn the_sample_plugin_loads_with_its_three_contributions() {
        let description = ExtismPluginHost.load(&fixture::tally()).unwrap();

        assert_eq!(description.display_name, "Tally");
        assert!(matches!(description.logo, Some(Logo::Path(_))));
        assert_eq!(
            description.contributions,
            Contributions {
                has_indicator: true,
                commands: vec![
                    Command {
                        identifier: CommandIdentifier("add".to_owned()),
                        title: "Add one".to_owned(),
                    },
                    Command {
                        identifier: CommandIdentifier("reset".to_owned()),
                        title: "Start again".to_owned(),
                    },
                ],
                has_panel: true,
            }
        );
    }

    #[test]
    fn a_module_that_describes_itself_with_something_else_says_why() {
        let folder = fixture::TemporaryFolder::new("unreadable");
        let module = folder.module("unreadable", &fixture::describing("not a manifest"));

        let error = ExtismPluginHost.load(&module).unwrap_err();

        assert_eq!(error.module, module.display().to_string());
        assert!(
            error.reason.starts_with("its manifest cannot be read"),
            "{}",
            error.reason
        );
    }

    #[test]
    fn a_module_of_a_later_contract_says_which_version_it_speaks() {
        let folder = fixture::TemporaryFolder::new("later");
        let manifest = r#"{\"contractVersion\":2,\"name\":\"Later\"}"#;
        let module = folder.module("later", &fixture::describing(manifest));

        let error = ExtismPluginHost.load(&module).unwrap_err();

        assert!(
            error.reason.contains("version 2 of the contract"),
            "{}",
            error.reason
        );
    }

    #[test]
    fn a_file_that_is_not_a_module_says_why() {
        let folder = fixture::TemporaryFolder::new("text");
        let module: PathBuf = folder.module("text", "this is not web assembly");

        let error = ExtismPluginHost.load(&module).unwrap_err();
        assert!(
            is_plain_line(&error.reason, MAXIMUM_REASON_LENGTH),
            "{:?}",
            error.reason
        );
        assert!(
            ExtismPluginHost
                .load(&module.with_extension("missing"))
                .is_err()
        );
        assert!(fs::exists(&module).unwrap());
    }
}
