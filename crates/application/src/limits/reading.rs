use super::LimitWindow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitsReading {
    Read(Vec<LimitWindow>),
    Unavailable,
    Failed,
}
