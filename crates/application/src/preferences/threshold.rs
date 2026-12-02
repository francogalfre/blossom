use std::time::Duration;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DoneThreshold {
    #[default]
    Any,
    HalfAMinute,
    OneMinute,
    TwoMinutes,
    FiveMinutes,
}

impl DoneThreshold {
    pub const ALL: [Self; 5] = [
        Self::Any,
        Self::HalfAMinute,
        Self::OneMinute,
        Self::TwoMinutes,
        Self::FiveMinutes,
    ];

    pub fn least_working_time(self) -> Duration {
        Duration::from_secs(match self {
            Self::Any => 0,
            Self::HalfAMinute => 30,
            Self::OneMinute => 60,
            Self::TwoMinutes => 120,
            Self::FiveMinutes => 300,
        })
    }
}
