use std::path::Path;

use blossom_application::ports::{PluginDescription, PluginError, PluginHost};
use blossom_protocol::plugin::PluginManifest;
use extism::convert::Json;
use extism::{Manifest, Plugin, Wasm};

use crate::logo::drawable;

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

        Ok(describe(description))
    }
}

fn describe(manifest: PluginManifest) -> PluginDescription {
    PluginDescription {
        display_name: manifest.display_name,
        logo: manifest.logo.and_then(drawable),
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::logo::Logo;

    use super::*;

    #[test]
    fn a_logo_from_the_catalog_reaches_the_description() {
        assert_eq!(
            described_logo(r#","logo":{"catalog":"vercel"}"#),
            Some(Logo::Catalog("vercel".to_owned()))
        );
    }

    #[test]
    fn a_logo_the_plugin_sends_reaches_the_description() {
        assert_eq!(
            described_logo(r#","logo":{"path":"M2 2h20v20H2z"}"#),
            Some(Logo::Path("M2 2h20v20H2z".to_owned()))
        );
    }

    #[test]
    fn a_plugin_without_a_logo_is_described_without_one() {
        assert_eq!(described_logo(""), None);
    }

    #[test]
    fn a_logo_the_host_cannot_use_is_dropped_and_the_plugin_stays() {
        for logo in [
            r#"{"path":"<svg onload=\"alert(1)\"/>"}"#,
            r#"{"catalog":"../vercel"}"#,
            r#"{"catalog":"vercel","path":"M2 2h20v20H2z"}"#,
            r#"{"url":"https://example.com/logo.svg"}"#,
        ] {
            assert_eq!(
                described_logo(&format!(r#","logo":{logo}"#)),
                None,
                "{logo}"
            );
        }
    }

    fn described_logo(logo_member: &str) -> Option<Logo> {
        let manifest = format!(r#"{{"displayName":"Vercel"{logo_member}}}"#);
        let Ok(manifest) = serde_json::from_str::<PluginManifest>(&manifest) else {
            panic!("the host could not read {manifest}");
        };
        let description = describe(manifest);
        assert_eq!(description.display_name, "Vercel");
        description.logo
    }
}
