use std::path::Path;

use blossom_domain::logo::Logo;
use thiserror::Error;

use crate::plugin::Contributions;

pub trait PluginHost {
    fn load(&self, module: &Path) -> Result<PluginDescription, PluginError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDescription {
    pub display_name: String,
    pub logo: Option<Logo>,
    pub contributions: Contributions,
}

#[derive(Debug, Error)]
#[error("could not load plugin `{module}`: {reason}")]
pub struct PluginError {
    pub module: String,
    pub reason: String,
}
