use blossom_domain::session::StageStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub title: String,
    pub subtitle: Option<String>,
    pub value: Option<String>,
    pub status: Option<StageStatus>,
}
