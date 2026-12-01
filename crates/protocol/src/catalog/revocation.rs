use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revocation {
    pub sha256: String,
    pub identifier: String,
    pub version: String,
    pub reason: String,
}
