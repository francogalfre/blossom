use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookTemplate {
    pub path: PathBuf,
    pub target: PathBuf,
    pub digest: String,
}
