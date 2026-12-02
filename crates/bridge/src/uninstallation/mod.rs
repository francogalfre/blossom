mod kept;
mod summary;

pub use kept::KeptEntry;
pub use summary::UninstallationSummary;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_infrastructure::uninstallation;

#[derive(uniffi::Object)]
pub struct Uninstallation {
    plan: uninstallation::Uninstallation,
}

#[uniffi::export]
pub fn plan_uninstallation(
    home_path: String,
    folder_path: String,
    removes_backups: bool,
) -> Option<Arc<Uninstallation>> {
    uninstallation::Uninstallation::plan(
        Path::new(&home_path),
        &PathBuf::from(folder_path),
        removes_backups,
    )
    .map(|plan| Arc::new(Uninstallation { plan }))
}

#[uniffi::export]
impl Uninstallation {
    pub fn summary(&self) -> UninstallationSummary {
        UninstallationSummary::from(&self.plan)
    }

    pub fn carry_out(&self) -> Vec<String> {
        self.plan
            .carry_out()
            .into_iter()
            .map(|path| path.display().to_string())
            .collect()
    }
}
