mod command;

pub use command::AdapterCommand;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Configuration {
    pub adapters: Vec<AdapterCommand>,
}
