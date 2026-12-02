use blossom_application::preferences;

#[derive(uniffi::Enum)]
pub enum DoneThreshold {
    Any,
    HalfAMinute,
    OneMinute,
    TwoMinutes,
    FiveMinutes,
}

impl From<preferences::DoneThreshold> for DoneThreshold {
    fn from(threshold: preferences::DoneThreshold) -> Self {
        match threshold {
            preferences::DoneThreshold::Any => Self::Any,
            preferences::DoneThreshold::HalfAMinute => Self::HalfAMinute,
            preferences::DoneThreshold::OneMinute => Self::OneMinute,
            preferences::DoneThreshold::TwoMinutes => Self::TwoMinutes,
            preferences::DoneThreshold::FiveMinutes => Self::FiveMinutes,
        }
    }
}

impl From<DoneThreshold> for preferences::DoneThreshold {
    fn from(threshold: DoneThreshold) -> Self {
        match threshold {
            DoneThreshold::Any => Self::Any,
            DoneThreshold::HalfAMinute => Self::HalfAMinute,
            DoneThreshold::OneMinute => Self::OneMinute,
            DoneThreshold::TwoMinutes => Self::TwoMinutes,
            DoneThreshold::FiveMinutes => Self::FiveMinutes,
        }
    }
}
