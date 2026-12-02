use blossom_application::preferences;

#[derive(uniffi::Enum)]
pub enum LimitThreshold {
    Off,
    Fifty,
    SeventyFive,
    Ninety,
    NinetyFive,
}

impl From<preferences::LimitThreshold> for LimitThreshold {
    fn from(threshold: preferences::LimitThreshold) -> Self {
        match threshold {
            preferences::LimitThreshold::Off => Self::Off,
            preferences::LimitThreshold::Fifty => Self::Fifty,
            preferences::LimitThreshold::SeventyFive => Self::SeventyFive,
            preferences::LimitThreshold::Ninety => Self::Ninety,
            preferences::LimitThreshold::NinetyFive => Self::NinetyFive,
        }
    }
}

impl From<LimitThreshold> for preferences::LimitThreshold {
    fn from(threshold: LimitThreshold) -> Self {
        match threshold {
            LimitThreshold::Off => Self::Off,
            LimitThreshold::Fifty => Self::Fifty,
            LimitThreshold::SeventyFive => Self::SeventyFive,
            LimitThreshold::Ninety => Self::Ninety,
            LimitThreshold::NinetyFive => Self::NinetyFive,
        }
    }
}
