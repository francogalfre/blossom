use blossom_application::catalog::{CatalogRecord, Revocation};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub(super) struct CatalogDocument {
    #[serde(default)]
    sequence: u64,
    #[serde(default)]
    digest: String,
    #[serde(default)]
    revoked: Vec<RevocationDocument>,
    #[serde(default)]
    installed: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct RevocationDocument {
    sha256: String,
    identifier: String,
    version: String,
    reason: String,
}

impl From<CatalogDocument> for CatalogRecord {
    fn from(document: CatalogDocument) -> Self {
        Self {
            sequence: document.sequence,
            digest: document.digest,
            revoked: document
                .revoked
                .into_iter()
                .map(|revocation| Revocation {
                    digest: revocation.sha256,
                    identifier: revocation.identifier,
                    version: revocation.version,
                    reason: revocation.reason,
                })
                .collect(),
            installed: document.installed,
        }
    }
}

impl From<&CatalogRecord> for CatalogDocument {
    fn from(record: &CatalogRecord) -> Self {
        Self {
            sequence: record.sequence,
            digest: record.digest.clone(),
            revoked: record
                .revoked
                .iter()
                .map(|revocation| RevocationDocument {
                    sha256: revocation.digest.clone(),
                    identifier: revocation.identifier.clone(),
                    version: revocation.version.clone(),
                    reason: revocation.reason.clone(),
                })
                .collect(),
            installed: record.installed.clone(),
        }
    }
}
