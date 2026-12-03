use super::BlockKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanBlock {
    pub kind: BlockKind,
    pub is_quoted: bool,
}
