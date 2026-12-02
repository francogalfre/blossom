#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HooksFault {
    NotJson,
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
