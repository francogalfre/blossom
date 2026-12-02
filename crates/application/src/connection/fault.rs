#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
