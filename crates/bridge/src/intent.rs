use blossom_application::intent;

#[derive(uniffi::Enum)]
pub enum Intent {
    DismissFinishedSessions,
}

impl From<Intent> for intent::Intent {
    fn from(intent: Intent) -> Self {
        match intent {
            Intent::DismissFinishedSessions => Self::DismissFinishedSessions,
        }
    }
}
