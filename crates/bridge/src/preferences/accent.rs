use blossom_application::preferences;

#[derive(uniffi::Enum)]
pub enum Accent {
    Bloom,
    Violet,
    Sky,
    Graphite,
}

impl From<preferences::Accent> for Accent {
    fn from(accent: preferences::Accent) -> Self {
        match accent {
            preferences::Accent::Bloom => Self::Bloom,
            preferences::Accent::Violet => Self::Violet,
            preferences::Accent::Sky => Self::Sky,
            preferences::Accent::Graphite => Self::Graphite,
        }
    }
}

impl From<Accent> for preferences::Accent {
    fn from(accent: Accent) -> Self {
        match accent {
            Accent::Bloom => Self::Bloom,
            Accent::Violet => Self::Violet,
            Accent::Sky => Self::Sky,
            Accent::Graphite => Self::Graphite,
        }
    }
}
