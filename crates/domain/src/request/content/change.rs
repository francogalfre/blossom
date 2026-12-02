use super::Difference;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub file_name: String,
    pub before: Option<String>,
    pub after: String,
}

impl FileChange {
    pub fn difference(&self) -> Difference {
        Difference::between(self.before.as_deref(), &self.after)
    }
}
