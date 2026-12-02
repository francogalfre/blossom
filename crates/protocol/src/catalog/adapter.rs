use serde::{Deserialize, Serialize};

use super::hook::CatalogHook;
use super::kind::CatalogKind;
use super::tool::CatalogTool;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAdapter {
    pub identifier: String,
    pub version: String,
    pub kind: CatalogKind,
    pub display_name: String,
    pub description: String,
    pub tool: CatalogTool,
    pub size: u64,
    pub sha256: String,
    pub hooks: Vec<CatalogHook>,
    pub passed: bool,
}
