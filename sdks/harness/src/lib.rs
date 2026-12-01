#![deny(unused, dead_code)]

pub mod catalog;
mod conformance;
mod loaded;
mod module;
mod recorded;
mod temporary;
mod workspace;

pub use blossom_application::plugin::{
    Access, Answer, Block, CommandIdentifier, Indicator, Panel, Question, Row,
};
pub use blossom_protocol::plugin::NetworkResponse;
pub use conformance::{Breach, Rule, breaches, conforms};
pub use loaded::LoadedPlugin;
pub use recorded::Recorded;
pub use temporary::TemporaryFolder;

#[cfg(test)]
mod tests;
