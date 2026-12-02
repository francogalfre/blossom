#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PeekGrouping {
    #[default]
    Agent,
    Project,
}
