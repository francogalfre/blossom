use std::path::{Path, PathBuf};

use blossom_application::plugin::PluginKind;
use blossom_infrastructure::plugin::extension;

const PUBLIC: &str = "public";
const PUBLISHED: &str = "published";
const MODULES: &str = "modules";
const ADAPTERS: &str = "adapters";
const INDEX: &str = "index.json";
const SIGNATURE: &str = "index.sig";
const REVOKED: &str = "revoked.json";
const CONFIGURATION: &str = "vercel.json";

pub(crate) struct Layout {
    root: PathBuf,
}

impl Layout {
    pub(crate) fn of_this_repository() -> Self {
        Self::at(Path::new(env!("CARGO_MANIFEST_DIR")))
    }

    pub(crate) fn at(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    pub(crate) fn repository(&self) -> PathBuf {
        self.root.join("../..")
    }

    pub(crate) fn public(&self) -> PathBuf {
        self.root.join(PUBLIC)
    }

    pub(crate) fn index(&self) -> PathBuf {
        self.public().join(INDEX)
    }

    pub(crate) fn signature(&self) -> PathBuf {
        self.public().join(SIGNATURE)
    }

    pub(crate) fn modules(&self) -> PathBuf {
        self.public().join(MODULES)
    }

    pub(crate) fn module(&self, identifier: &str, version: &str, kind: PluginKind) -> PathBuf {
        self.modules()
            .join(identifier)
            .join(format!("{version}.{}", extension(kind)))
    }

    pub(crate) fn adapters(&self) -> PathBuf {
        self.public().join(ADAPTERS)
    }

    pub(crate) fn package(&self, identifier: &str, version: &str) -> PathBuf {
        self.adapters().join(identifier).join(version)
    }

    pub(crate) fn published_configuration(&self) -> PathBuf {
        self.public().join(CONFIGURATION)
    }

    pub(crate) fn published_index(&self) -> PathBuf {
        self.root.join(PUBLISHED).join(INDEX)
    }

    pub(crate) fn published_signature(&self) -> PathBuf {
        self.root.join(PUBLISHED).join(SIGNATURE)
    }

    pub(crate) fn revoked(&self) -> PathBuf {
        self.root.join(REVOKED)
    }

    pub(crate) fn configuration(&self) -> PathBuf {
        self.root.join(CONFIGURATION)
    }
}
