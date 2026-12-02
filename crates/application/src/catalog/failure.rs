#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogFailure {
    Unconfigured,
    Unpublished,
    Unreachable(String),
    Answered(u16),
    TooLarge,
    Unsigned,
    Malformed(String),
    Older { accepted: u64, served: u64 },
    Rewritten(u64),
    Altered,
}
