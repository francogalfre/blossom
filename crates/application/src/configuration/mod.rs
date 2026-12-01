mod command;

pub use command::AdapterCommand;

use crate::preferences::Preferences;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Configuration {
    pub adapters: Vec<AdapterCommand>,
    pub preferences: Preferences,
}
