mod command;

pub use command::AdapterCommand;

use std::collections::BTreeMap;

use crate::plugin::{PluginIdentifier, PluginSettings};
use crate::preferences::Preferences;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Configuration {
    pub adapters: Vec<AdapterCommand>,
    pub preferences: Preferences,
    pub plugins: BTreeMap<PluginIdentifier, PluginSettings>,
}
