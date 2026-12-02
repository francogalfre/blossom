use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Answer {
    pub(crate) data: Option<Data>,
}

#[derive(Deserialize)]
pub(crate) struct Data {
    pub(crate) waiting: Search,
    pub(crate) yours: Search,
}

#[derive(Deserialize)]
pub(crate) struct Search {
    #[serde(rename = "issueCount")]
    pub(crate) issue_count: u64,
    pub(crate) nodes: Vec<Option<Node>>,
}

#[derive(Deserialize)]
pub(crate) struct Node {
    pub(crate) number: Option<u64>,
    pub(crate) title: Option<String>,
    #[serde(rename = "updatedAt")]
    pub(crate) updated_at: Option<String>,
    #[serde(rename = "isDraft")]
    pub(crate) is_draft: Option<bool>,
    pub(crate) repository: Option<Repository>,
    #[serde(rename = "reviewDecision")]
    pub(crate) review_decision: Option<String>,
    #[serde(rename = "statusCheckRollup")]
    pub(crate) status_check_rollup: Option<Rollup>,
}

#[derive(Deserialize)]
pub(crate) struct Repository {
    #[serde(rename = "nameWithOwner")]
    pub(crate) name_with_owner: String,
}

#[derive(Deserialize)]
pub(crate) struct Rollup {
    pub(crate) state: String,
}
