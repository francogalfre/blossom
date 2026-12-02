#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticContext {
    pub identity: String,
    pub version: String,
    pub commit: String,
    pub system_version: String,
    pub model: String,
}
