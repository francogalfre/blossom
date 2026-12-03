use blossom_application::acting::Refusal;

#[derive(uniffi::Enum)]
pub enum ActingRefusal {
    Unable,
    Unknown,
    Held,
    Refused,
    Unanswered,
    UnusableFolder,
    Lost,
    Crowded,
}

impl From<Refusal> for ActingRefusal {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Unable => Self::Unable,
            Refusal::Unknown => Self::Unknown,
            Refusal::Held => Self::Held,
            Refusal::Refused => Self::Refused,
            Refusal::Unanswered => Self::Unanswered,
            Refusal::UnusableFolder => Self::UnusableFolder,
            Refusal::Lost => Self::Lost,
            Refusal::Crowded => Self::Crowded,
        }
    }
}
