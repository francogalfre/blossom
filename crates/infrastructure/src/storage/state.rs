use serde::Deserialize;
use serde_json::{Map, Value};

use super::catalog::CatalogDocument;
use super::introduction::IntroductionDocument;

#[derive(Deserialize)]
pub(super) struct StateDocument {
    #[serde(default)]
    pub catalog: Option<CatalogDocument>,
    #[serde(default)]
    pub introduction: Option<IntroductionDocument>,
    #[serde(default)]
    pub plugins: Map<String, Value>,
    #[serde(default)]
    pub folders: Vec<String>,
    #[serde(default)]
    pub worktrees: Vec<Value>,
}
