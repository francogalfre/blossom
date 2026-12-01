use std::path::{Path, PathBuf};

use blossom_application::plugin::PluginKind;

use super::module::MAXIMUM_MODULE_SIZE;

pub(crate) const MODULE_EXTENSION: &str = "wasm";
pub(crate) const SCRIPT_EXTENSION: &str = "js";
pub(crate) const MAXIMUM_SCRIPT_SIZE: u64 = 4 * 1024 * 1024;
pub const KINDS: [PluginKind; 2] = [PluginKind::Module, PluginKind::Script];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PluginFile {
    pub(super) path: PathBuf,
    pub(super) kind: PluginKind,
}

pub fn extension(kind: PluginKind) -> &'static str {
    match kind {
        PluginKind::Module => MODULE_EXTENSION,
        PluginKind::Script => SCRIPT_EXTENSION,
    }
}

pub(crate) fn largest(kind: PluginKind) -> u64 {
    match kind {
        PluginKind::Module => MAXIMUM_MODULE_SIZE,
        PluginKind::Script => MAXIMUM_SCRIPT_SIZE,
    }
}

pub fn kind_of(path: &Path) -> PluginKind {
    let is_a_script = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(SCRIPT_EXTENSION));
    match is_a_script {
        true => PluginKind::Script,
        false => PluginKind::Module,
    }
}
