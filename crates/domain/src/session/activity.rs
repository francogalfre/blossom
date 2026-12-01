use super::Progress;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub description: String,
    pub progress: Option<Progress>,
}
