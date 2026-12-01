#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginFailure {
    Unreadable(String),
    TooLarge,
    Unsupported(String),
    Exhausted,
    Incompatible(u32),
    Invalid(String),
    NotStored(String),
    Mismatched(String),
}
