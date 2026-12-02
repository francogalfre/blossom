use blossom_application::preferences;

#[derive(uniffi::Enum)]
pub enum PeekGrouping {
    Agent,
    Project,
}

impl From<preferences::PeekGrouping> for PeekGrouping {
    fn from(grouping: preferences::PeekGrouping) -> Self {
        match grouping {
            preferences::PeekGrouping::Agent => Self::Agent,
            preferences::PeekGrouping::Project => Self::Project,
        }
    }
}

impl From<PeekGrouping> for preferences::PeekGrouping {
    fn from(grouping: PeekGrouping) -> Self {
        match grouping {
            PeekGrouping::Agent => Self::Agent,
            PeekGrouping::Project => Self::Project,
        }
    }
}
