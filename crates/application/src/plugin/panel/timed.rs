use crate::plugin::Timer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedRow {
    pub title: String,
    pub subtitle: Option<String>,
    pub timer: Timer,
}
