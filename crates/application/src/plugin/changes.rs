#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    pub alarm: Option<AlarmChange>,
    pub kept: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlarmChange {
    Set(u64),
    Cleared,
}
