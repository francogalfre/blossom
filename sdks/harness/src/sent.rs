#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub method: String,
    pub url: String,
    pub content_type: Option<String>,
    pub body: Option<String>,
}
