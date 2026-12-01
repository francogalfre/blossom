mod option;

pub use option::{PermissionOption, PermissionOptionIdentifier, PermissionOptionKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRequest {
    pub description: String,
    pub options: Vec<PermissionOption>,
}

impl PermissionRequest {
    pub fn offers(&self, option_identifier: &PermissionOptionIdentifier) -> bool {
        self.options
            .iter()
            .any(|option| &option.identifier == option_identifier)
    }

    pub fn approves_with(&self, option_identifier: &PermissionOptionIdentifier) -> bool {
        self.options
            .iter()
            .any(|option| &option.identifier == option_identifier && option.kind.is_approval())
    }
}
