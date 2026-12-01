use blossom_application::plugin::CredentialKind;

#[derive(uniffi::Enum)]
pub enum PluginCredentialKind {
    Bearer,
    Token,
    Authorization,
    ApiKey,
}

impl From<CredentialKind> for PluginCredentialKind {
    fn from(kind: CredentialKind) -> Self {
        match kind {
            CredentialKind::Bearer => Self::Bearer,
            CredentialKind::Token => Self::Token,
            CredentialKind::Authorization => Self::Authorization,
            CredentialKind::ApiKey => Self::ApiKey,
        }
    }
}
