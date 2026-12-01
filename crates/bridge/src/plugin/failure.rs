use blossom_application::plugin;

#[derive(uniffi::Enum)]
pub enum PluginFailure {
    Unreadable { detail: String },
    TooLarge,
    Unsupported { detail: String },
    Exhausted,
    Incompatible { contract_version: u32 },
    Invalid { detail: String },
    NotStored { detail: String },
    Mismatched { detail: String },
}

impl From<plugin::PluginFailure> for PluginFailure {
    fn from(failure: plugin::PluginFailure) -> Self {
        match failure {
            plugin::PluginFailure::Unreadable(detail) => Self::Unreadable { detail },
            plugin::PluginFailure::TooLarge => Self::TooLarge,
            plugin::PluginFailure::Unsupported(detail) => Self::Unsupported { detail },
            plugin::PluginFailure::Exhausted => Self::Exhausted,
            plugin::PluginFailure::Incompatible(contract_version) => {
                Self::Incompatible { contract_version }
            }
            plugin::PluginFailure::Invalid(detail) => Self::Invalid { detail },
            plugin::PluginFailure::NotStored(detail) => Self::NotStored { detail },
            plugin::PluginFailure::Mismatched(detail) => Self::Mismatched { detail },
        }
    }
}
