use blossom_application::connection;

#[derive(uniffi::Enum)]
pub enum HooksFault {
    NotJson,
    NotToml,
    NotYaml,
    TurnedOff,
    NotUnderstood,
    TooLarge,
    HardLinked,
    NotAFile,
    NotYours,
    ReadOnly,
    Unreadable,
    ChangedMeanwhile,
    NotWritten,
    MissingTemplate,
}

impl From<connection::HooksFault> for HooksFault {
    fn from(fault: connection::HooksFault) -> Self {
        match fault {
            connection::HooksFault::NotJson => Self::NotJson,
            connection::HooksFault::NotToml => Self::NotToml,
            connection::HooksFault::NotYaml => Self::NotYaml,
            connection::HooksFault::TurnedOff => Self::TurnedOff,
            connection::HooksFault::NotUnderstood => Self::NotUnderstood,
            connection::HooksFault::TooLarge => Self::TooLarge,
            connection::HooksFault::HardLinked => Self::HardLinked,
            connection::HooksFault::NotAFile => Self::NotAFile,
            connection::HooksFault::NotYours => Self::NotYours,
            connection::HooksFault::ReadOnly => Self::ReadOnly,
            connection::HooksFault::Unreadable => Self::Unreadable,
            connection::HooksFault::ChangedMeanwhile => Self::ChangedMeanwhile,
            connection::HooksFault::NotWritten => Self::NotWritten,
            connection::HooksFault::MissingTemplate => Self::MissingTemplate,
        }
    }
}
