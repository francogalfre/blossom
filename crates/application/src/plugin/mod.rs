mod access;
mod answer;
mod capability;
mod command;
mod contributions;
mod credential;
mod description;
mod failure;
mod folder;
mod identifier;
mod indicator;
mod installed;
mod intent;
mod kind;
mod limit;
mod panel;
mod question;
mod registry;
mod rejection;
mod report;
mod secret;
mod setting;
mod settings;
mod status;
mod task;

#[cfg(test)]
mod asking;
#[cfg(test)]
mod granting;
#[cfg(test)]
mod tests;

pub use access::Access;
pub use answer::Answer;
pub use capability::Capability;
pub use command::{Command, CommandIdentifier};
pub use contributions::Contributions;
pub use credential::{Credential, CredentialKind, UnkeptCredential};
pub use description::PluginDescription;
pub use failure::PluginFailure;
pub use folder::{Folder, FolderName, FolderRefusal, RefusedFolder};
pub use identifier::PluginIdentifier;
pub use indicator::Indicator;
pub use installed::InstalledPlugin;
pub use intent::PluginIntent;
pub use kind::PluginKind;
pub use limit::TIME_LIMIT;
pub use panel::{Block, Button, Link, Meter, OpenPanel, Panel, PanelContent, Row};
pub use question::Question;
pub use registry::PluginRegistry;
pub use rejection::Rejection;
pub use report::PluginReport;
pub use secret::Secret;
pub use setting::{MAXIMUM_SETTING_LENGTH, RefusedSetting, Setting, SettingKey, is_setting_value};
pub use settings::PluginSettings;
pub use status::PluginStatus;
pub use task::{PluginTask, tasks};
