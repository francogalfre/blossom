mod adapter;
mod command;
mod source;

pub use adapter::ConfiguredAdapter;
pub use command::AdapterCommand;
pub use source::AdapterSource;

use std::collections::BTreeMap;

use crate::catalog::CatalogRecord;
use crate::plugin::{PluginIdentifier, PluginSettings};
use crate::preferences::Preferences;
use crate::state::IntroductionStep;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Configuration {
    pub adapters: Vec<ConfiguredAdapter>,
    pub preferences: Preferences,
    pub is_new: bool,
    pub plugins: BTreeMap<PluginIdentifier, PluginSettings>,
    pub catalog: CatalogRecord,
    pub introduction: Option<IntroductionStep>,
}
