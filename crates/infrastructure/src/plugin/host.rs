use std::path::Path;

use blossom_application::ports::{PluginDescription, PluginError, PluginHost};
use blossom_protocol::plugin::PluginManifest;
use extism::convert::Json;
use extism::{Manifest, Plugin, Wasm};

const DESCRIBE_EXPORT: &str = "describe";

pub struct ExtismPluginHost;

impl PluginHost for ExtismPluginHost {
    fn load(&self, module: &Path) -> Result<PluginDescription, PluginError> {
        let failure = |reason: extism::Error| PluginError {
            module: module.display().to_string(),
            reason: reason.to_string(),
        };

        let manifest = Manifest::new([Wasm::file(module)]);
        let mut plugin = Plugin::new(&manifest, [], false).map_err(failure)?;
        let Json(description) = plugin
            .call::<(), Json<PluginManifest>>(DESCRIBE_EXPORT, ())
            .map_err(failure)?;

        Ok(PluginDescription {
            display_name: description.display_name,
        })
    }
}
