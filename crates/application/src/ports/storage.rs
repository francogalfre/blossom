use std::collections::BTreeMap;

use thiserror::Error;

use crate::acting::Folder;
use crate::catalog::CatalogRecord;
use crate::configuration::{Configuration, ConfiguredAdapter};
use crate::plugin::{PluginIdentifier, PluginRecord, PluginSettings};
use crate::preferences::Preferences;
use crate::state::IntroductionStep;
use crate::worktree::MadeWorktree;

pub trait ConfigurationStore: Send + Sync {
    fn load(&self) -> Result<Configuration, StorageError>;

    fn save_preferences(&self, preferences: &Preferences) -> Result<(), NotSaved>;

    fn save_adapters(&self, adapters: &[ConfiguredAdapter]) -> Result<(), NotSaved>;

    fn save_plugins(
        &self,
        settings: &BTreeMap<PluginIdentifier, PluginSettings>,
    ) -> Result<(), NotSaved>;

    fn save_catalog(&self, record: &CatalogRecord) -> Result<(), NotSaved>;

    fn save_plugin_records(
        &self,
        records: &BTreeMap<PluginIdentifier, PluginRecord>,
    ) -> Result<(), NotSaved>;

    fn save_introduction(&self, introduction: Option<IntroductionStep>) -> Result<(), NotSaved>;

    fn save_folders(&self, folders: &[Folder]) -> Result<(), NotSaved>;

    fn save_worktrees(&self, worktrees: &[MadeWorktree]) -> Result<(), NotSaved>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotSaved;

#[derive(Debug, Error)]
#[error("could not read the configuration at `{location}`: {reason}")]
pub struct StorageError {
    pub location: String,
    pub reason: String,
}
