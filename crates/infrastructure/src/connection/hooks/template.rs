use super::format::Format;
use super::layout::Layout;
use super::{json, toml, yaml};

pub(crate) enum Template {
    Json(json::Template),
    Toml(toml::Template),
    Yaml(yaml::Template),
}

impl Template {
    pub(crate) fn read(text: &str, layout: &Layout) -> Option<Self> {
        match layout.format {
            Format::Json => json::Template::read(text, layout).map(Self::Json),
            Format::Toml => toml::Template::read(text, layout).map(Self::Toml),
            Format::Yaml => yaml::Template::read(text, layout).map(Self::Yaml),
        }
    }
}
