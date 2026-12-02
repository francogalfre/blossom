use serde::Deserialize;

use super::catalog::CatalogDocument;
use super::introduction::IntroductionDocument;

#[derive(Deserialize)]
pub(super) struct StateDocument {
    #[serde(default)]
    pub catalog: Option<CatalogDocument>,
    #[serde(default)]
    pub introduction: Option<IntroductionDocument>,
}
