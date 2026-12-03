#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangedLine {
    Kept(String),
    Added(String),
    Removed(String),
    Folded(usize),
}
