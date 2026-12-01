#![deny(unused, dead_code)]

mod conformance;
mod loaded;
mod module;
mod recorded;
mod sent;
mod stopped;
mod temporary;

pub use blossom_application::plugin::{
    Access, Answer, Block, CommandIdentifier, FolderName, Indicator, Panel, Question, Row,
    SettingKey,
};
pub use blossom_protocol::plugin::{Moment, NetworkResponse};
pub use conformance::{Breach, Rule, breaches, conforms};
pub use loaded::LoadedPlugin;
pub use recorded::Recorded;
pub use sent::Sent;
pub use temporary::TemporaryFolder;

#[cfg(test)]
mod tests;
