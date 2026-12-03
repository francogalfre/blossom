use std::path::Path;

use blossom_application::connection::HooksFault;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    Json,
    Toml,
    Yaml,
    Module,
}

impl Format {
    pub(crate) fn of(target: &Path) -> Option<Self> {
        match target.extension()?.to_str()? {
            "json" => Some(Self::Json),
            "toml" => Some(Self::Toml),
            "yaml" | "yml" => Some(Self::Yaml),
            "ts" => Some(Self::Module),
            _ => None,
        }
    }

    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Module => "ts",
        }
    }

    pub(crate) fn malformed(self) -> HooksFault {
        match self {
            Self::Json => HooksFault::NotJson,
            Self::Toml => HooksFault::NotToml,
            Self::Yaml => HooksFault::NotYaml,
            Self::Module => HooksFault::NotUnderstood,
        }
    }
}
