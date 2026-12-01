#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginFailure {
    Unreadable(String),
    TooLarge,
    Exhausted,
    Incompatible(u32),
    Invalid(String),
    NotStored(String),
}
