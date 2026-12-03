#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Unable,
    Unknown,
    Held,
    Refused,
    Unanswered,
    UnusableFolder,
    Lost,
    Crowded,
}
