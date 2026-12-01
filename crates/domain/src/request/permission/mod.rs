mod option;

pub use option::{PermissionOption, PermissionOptionIdentifier, PermissionOptionKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRequest {
    pub description: String,
    pub options: Vec<PermissionOption>,
}

impl PermissionRequest {
    pub fn option(
        &self,
        option_identifier: &PermissionOptionIdentifier,
    ) -> Option<&PermissionOption> {
        self.options
            .iter()
            .find(|option| &option.identifier == option_identifier)
    }
}
