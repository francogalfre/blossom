#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timer {
    Until(u64),
    Since(u64),
}
