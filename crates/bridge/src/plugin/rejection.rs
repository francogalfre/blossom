use blossom_application::plugin;

use super::failure::PluginFailure;

#[derive(uniffi::Record)]
pub struct PluginRejection {
    pub file_name: String,
    pub failure: PluginFailure,
}

impl From<plugin::Rejection> for PluginRejection {
    fn from(rejection: plugin::Rejection) -> Self {
        Self {
            file_name: rejection.file_name,
            failure: rejection.failure.into(),
        }
    }
}
