use blossom_application::connection::{Hooks, HooksFault};

use super::format::Format;
use super::layout::Layout;
use super::template::Template;
use super::{json, module, toml, yaml};

pub(crate) fn inspect(text: &str, template: &Template, layout: &Layout) -> Hooks {
    match template {
        Template::Json(template) => json::inspect(text, template, layout),
        Template::Toml(template) => toml::inspect(text, template, layout),
        Template::Yaml(template) => yaml::inspect(text, template, layout),
        Template::Module(template) => module::inspect(text, template, layout),
    }
}

pub(crate) fn installed(
    text: &str,
    template: &Template,
    layout: &Layout,
) -> Result<Option<String>, HooksFault> {
    match template {
        Template::Json(template) => json::installed(text, template, layout),
        Template::Toml(template) => toml::installed(text, template, layout),
        Template::Yaml(template) => yaml::installed(text, template, layout),
        Template::Module(template) => module::installed(text, template, layout),
    }
}

pub(crate) fn removed(
    text: &str,
    layout: &Layout,
    template: Option<&Template>,
) -> Result<Option<String>, HooksFault> {
    match layout.format {
        Format::Json => json::removed(text, layout),
        Format::Toml => toml::removed(
            text,
            layout,
            match template {
                Some(Template::Toml(template)) => Some(template),
                _ => None,
            },
        ),
        Format::Yaml => yaml::removed(text, layout),
        Format::Module => Ok(module::removed(text, layout)),
    }
}
