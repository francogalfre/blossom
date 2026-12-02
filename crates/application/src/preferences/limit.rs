#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LimitThreshold {
    #[default]
    Off,
    Fifty,
    SeventyFive,
    Ninety,
    NinetyFive,
}

impl LimitThreshold {
    pub const ALL: [Self; 5] = [
        Self::Off,
        Self::Fifty,
        Self::SeventyFive,
        Self::Ninety,
        Self::NinetyFive,
    ];

    pub fn percent(self) -> Option<u8> {
        match self {
            Self::Off => None,
            Self::Fifty => Some(50),
            Self::SeventyFive => Some(75),
            Self::Ninety => Some(90),
            Self::NinetyFive => Some(95),
        }
    }
}
