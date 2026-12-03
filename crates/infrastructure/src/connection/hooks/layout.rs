use super::format::Format;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Grouped,
    Nested,
    Flat,
    Named,
    Listed,
}

#[derive(Debug, Clone)]
pub(crate) struct Layout {
    pub(crate) marker: String,
    pub(crate) shape: Shape,
    pub(crate) format: Format,
}

impl Layout {
    pub(super) fn is_ours(&self, command: &str) -> bool {
        command.contains(&self.marker)
    }
}
