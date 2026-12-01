mod adapter;
mod command;

pub use adapter::ConfiguredAdapter;
pub use command::AdapterCommand;

use crate::preferences::Preferences;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Configuration {
    pub adapters: Vec<ConfiguredAdapter>,
    pub preferences: Preferences,
    pub is_new: bool,
}
