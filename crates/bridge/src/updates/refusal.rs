use blossom_application::updates;

#[derive(uniffi::Enum)]
pub enum UpdateRefusal {
    DevelopmentBuild,
    NoKey,
    Translocated,
    ReadOnlyVolume,
    UnwritableFolder,
}

impl From<updates::UpdateRefusal> for UpdateRefusal {
    fn from(refusal: updates::UpdateRefusal) -> Self {
        match refusal {
            updates::UpdateRefusal::DevelopmentBuild => Self::DevelopmentBuild,
            updates::UpdateRefusal::NoKey => Self::NoKey,
            updates::UpdateRefusal::Translocated => Self::Translocated,
            updates::UpdateRefusal::ReadOnlyVolume => Self::ReadOnlyVolume,
            updates::UpdateRefusal::UnwritableFolder => Self::UnwritableFolder,
        }
    }
}
