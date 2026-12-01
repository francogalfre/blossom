use serde::Deserialize;

use crate::project::Project;
use crate::toml;

pub(crate) struct Kind {
    pub(crate) path: &'static str,
    pub(crate) read: fn(&str) -> Option<Project>,
}

#[derive(Deserialize)]
struct Package {
    name: Option<String>,
    version: Option<String>,
}

pub(crate) const KINDS: [Kind; 3] = [
    Kind {
        path: "~/.config/blossom/manifest/package.json",
        read: node,
    },
    Kind {
        path: "~/.config/blossom/manifest/Cargo.toml",
        read: rust,
    },
    Kind {
        path: "~/.config/blossom/manifest/pyproject.toml",
        read: python,
    },
];

fn node(text: &str) -> Option<Project> {
    let package: Package = serde_json::from_str(text).ok()?;
    Some(Project {
        label: "Node",
        name: package.name,
        version: package.version,
    })
}

fn rust(text: &str) -> Option<Project> {
    Some(Project {
        label: "Rust",
        name: toml::value(text, "package", "name")
            .or_else(|| toml::has_table(text, "workspace").then(|| "workspace".to_owned())),
        version: toml::value(text, "package", "version")
            .or_else(|| toml::value(text, "workspace.package", "version")),
    })
}

fn python(text: &str) -> Option<Project> {
    Some(Project {
        label: "Python",
        name: toml::value(text, "project", "name")
            .or_else(|| toml::value(text, "tool.poetry", "name")),
        version: toml::value(text, "project", "version")
            .or_else(|| toml::value(text, "tool.poetry", "version")),
    })
}
