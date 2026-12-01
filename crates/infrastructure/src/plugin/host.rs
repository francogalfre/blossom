use std::path::Path;

use blossom_application::ports::{PluginDescription, PluginError, PluginHost};
use blossom_protocol::plugin::PluginManifest;
use extism::convert::Json;
use extism::{Manifest, PluginBuilder, Wasm};

use super::translation::describe;

const DESCRIBE_EXPORT: &str = "describe";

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
            .map_err(|error| failure(error.to_string()))?;
        let Json(manifest) = plugin
            .call::<(), Json<PluginManifest>>(DESCRIBE_EXPORT, ())
            .map_err(|error| failure(error.to_string()))?;

        describe(manifest).map_err(failure)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use blossom_application::plugin::{Command, CommandIdentifier, Contributions};
    use blossom_domain::logo::Logo;

    use super::super::fixture;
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
        assert!(!error.reason.is_empty());
    }

    #[test]
    fn a_module_of_a_later_contract_says_which_version_it_speaks() {
        let folder = fixture::TemporaryFolder::new("later");
        let manifest = r#"{\"contractVersion\":2,\"displayName\":\"Later\"}"#;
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

        assert!(ExtismPluginHost.load(&module).is_err());
        assert!(
            ExtismPluginHost
                .load(&module.with_extension("missing"))
                .is_err()
        );
        assert!(fs::exists(&module).unwrap());
    }
}
