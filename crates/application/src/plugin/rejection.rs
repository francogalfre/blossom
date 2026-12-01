use super::PluginFailure;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub file_name: String,
    pub failure: PluginFailure,
}
