#![deny(unused, dead_code)]

mod alarm;
mod alert;
mod awakening;
mod block;
mod indicator;
mod kept;
mod limits;
mod logo;
mod manifest;
mod panel;
mod permissions;
mod result;
mod schema;
mod timed;
mod timer;
mod version;

#[cfg(test)]
mod tests;

pub use alarm::Alarm;
pub use alert::Alert;
pub use awakening::Awakening;
pub use block::Block;
pub use indicator::Indicator;
pub use kept::KeptText;
pub use limits::{LATEST_MOMENT, MAXIMUM_KEPT_LENGTH};
pub use manifest::PluginManifest;
pub use panel::Panel;
pub use permissions::Permissions;
pub use result::CommandResult;
pub use schema::plugin_schema;
pub use timed::TimedRow;
pub use timer::Timer;
pub use version::CONTRACT_VERSION;
