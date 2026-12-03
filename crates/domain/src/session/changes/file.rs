use super::ChangeKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub name: String,
    pub kind: ChangeKind,
    pub lines: Option<(u32, u32)>,
}

impl ChangedFile {
    pub fn new(name: String, kind: ChangeKind, lines: Option<(u64, u64)>) -> Self {
        Self {
            name,
            kind,
            lines: lines.map(|(added, removed)| {
                (
                    u32::try_from(added).unwrap_or(u32::MAX),
                    u32::try_from(removed).unwrap_or(u32::MAX),
                )
            }),
        }
    }
}
