use serde::{Deserialize, Serialize};

use super::command::CatalogCommand;
use super::kind::CatalogKind;
use crate::logo::Logo;
use crate::plugin::CredentialPermission;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub identifier: String,
    pub version: String,
    pub kind: CatalogKind,
    pub display_name: String,
    pub description: String,
    pub logo: Option<Logo>,
    pub size: u64,
    pub sha256: String,
    pub network: Vec<String>,
    pub sends: Vec<String>,
    pub tokens: Vec<CredentialPermission>,
    pub sends_with_token: Vec<String>,
    pub files: Vec<String>,
    pub folders: Vec<String>,
    pub settings: Vec<String>,
    pub hidden: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alerts: Option<bool>,
    pub indicator: bool,
    pub commands: Vec<CatalogCommand>,
    pub panel: bool,
    pub passed: bool,
}
