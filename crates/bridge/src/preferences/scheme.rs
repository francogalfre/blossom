use blossom_application::preferences;

#[derive(uniffi::Enum)]
pub enum Scheme {
    System,
    Light,
    Dark,
}

impl From<preferences::Scheme> for Scheme {
    fn from(scheme: preferences::Scheme) -> Self {
        match scheme {
            preferences::Scheme::System => Self::System,
            preferences::Scheme::Light => Self::Light,
            preferences::Scheme::Dark => Self::Dark,
        }
    }
}

impl From<Scheme> for preferences::Scheme {
    fn from(scheme: Scheme) -> Self {
        match scheme {
            Scheme::System => Self::System,
            Scheme::Light => Self::Light,
            Scheme::Dark => Self::Dark,
        }
    }
}
