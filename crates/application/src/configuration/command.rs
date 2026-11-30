use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterCommand {
    pub program: String,
    pub arguments: Vec<String>,
    pub working_directory: PathBuf,
}
