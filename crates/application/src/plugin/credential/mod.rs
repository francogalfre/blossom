mod kind;
mod unkept;

pub use kind::CredentialKind;
pub use unkept::UnkeptCredential;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub host: String,
    pub kind: CredentialKind,
}
