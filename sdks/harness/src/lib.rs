#![deny(unused, dead_code)]

pub mod catalog;
mod conformance;
mod loaded;
mod member;
mod module;
mod package;
mod recorded;
mod sent;
mod stopped;
mod temporary;

pub use blossom_application::plugin::{
    Access, Answer, Block, CommandIdentifier, Credential, CredentialKind, FolderName, Indicator,
    Link, Meter, Panel, PluginDescription, PluginFailure, Question, Row, SettingKey,
};
pub use blossom_domain::session::{Progress, StageStatus};
pub use blossom_protocol::plugin::{Moment, NetworkResponse};
pub use conformance::{Breach, Rule, breaches, conforms};
pub use loaded::{LoadedPlugin, kind, module};
pub use package::{BunPackage, bun_package};
pub use recorded::Recorded;
pub use sent::Sent;
pub use temporary::TemporaryFolder;

#[cfg(test)]
mod tests;
