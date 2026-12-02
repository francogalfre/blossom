use blossom_infrastructure::{connection, uninstallation};

use super::KeptEntry;

#[derive(uniffi::Record)]
pub struct UninstallationSummary {
    pub folder: String,
    pub hooks: Vec<HooksRemoval>,
    pub removed: Vec<String>,
    pub kept: Vec<KeptEntry>,
}

#[derive(uniffi::Record)]
pub struct HooksRemoval {
    pub tool: String,
    pub path: String,
    pub is_left_alone: bool,
}

impl From<&uninstallation::Uninstallation> for UninstallationSummary {
    fn from(plan: &uninstallation::Uninstallation) -> Self {
        Self {
            folder: plan.folder.display().to_string(),
            hooks: plan.hooks.iter().map(HooksRemoval::from).collect(),
            removed: plan
                .removed
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
            kept: plan.kept.iter().map(KeptEntry::from).collect(),
        }
    }
}

impl From<&connection::HooksRemoval> for HooksRemoval {
    fn from(removal: &connection::HooksRemoval) -> Self {
        Self {
            tool: removal.adapter.display_name().to_owned(),
            path: removal.path.display().to_string(),
            is_left_alone: removal.fault.is_some(),
        }
    }
}
