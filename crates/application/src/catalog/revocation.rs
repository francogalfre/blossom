#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revocation {
    pub digest: String,
    pub identifier: String,
    pub version: String,
    pub reason: String,
}
