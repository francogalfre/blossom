use blossom_application::diagnostic;

#[derive(uniffi::Record)]
pub struct DiagnosticContext {
    pub identity: String,
    pub version: String,
    pub commit: String,
    pub system_version: String,
    pub model: String,
}

impl From<DiagnosticContext> for diagnostic::DiagnosticContext {
    fn from(context: DiagnosticContext) -> Self {
        Self {
            identity: context.identity,
            version: context.version,
            commit: context.commit,
            system_version: context.system_version,
            model: context.model,
        }
    }
}
