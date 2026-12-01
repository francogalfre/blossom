use blossom_domain::session::Progress;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meter {
    pub label: String,
    pub value: Option<String>,
    pub progress: Option<Progress>,
}
