use serde::Deserialize;
use serde::de::IgnoredAny;

#[derive(Deserialize)]
pub(crate) struct Answer {
    pub(crate) data: Option<Data>,
    pub(crate) errors: Option<Vec<IgnoredAny>>,
}

#[derive(Deserialize)]
pub(crate) struct Data {
    pub(crate) viewer: Viewer,
}

#[derive(Deserialize)]
pub(crate) struct Viewer {
    #[serde(rename = "assignedIssues")]
    pub(crate) assigned_issues: Connection,
}

#[derive(Deserialize)]
pub(crate) struct Connection {
    pub(crate) nodes: Vec<Issue>,
    #[serde(rename = "pageInfo")]
    pub(crate) page_info: PageInfo,
}

#[derive(Deserialize)]
pub(crate) struct Issue {
    pub(crate) identifier: String,
    pub(crate) title: String,
}

#[derive(Deserialize)]
pub(crate) struct PageInfo {
    #[serde(rename = "hasNextPage")]
    pub(crate) has_next_page: bool,
}
