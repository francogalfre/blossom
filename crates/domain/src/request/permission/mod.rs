mod option;

pub use option::{PermissionOption, PermissionOptionKind};

use super::OptionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRequest {
    pub description: String,
    pub options: Vec<PermissionOption>,
}

impl PermissionRequest {
    pub fn option(&self, option_identifier: &OptionIdentifier) -> Option<&PermissionOption> {
        self.options
            .iter()
            .find(|option| &option.identifier == option_identifier)
    }
}
