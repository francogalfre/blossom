#![deny(unused, dead_code)]

pub mod acting;
pub mod cancellation;
pub mod catalog;
pub mod changes;
pub mod elicitation;
pub mod envelope;
pub mod initialize;
pub mod limits;
pub mod logo;
pub mod message;
pub mod permission;
pub mod plugin;
pub mod session;

mod schema;
mod version;

pub use schema::{plugin_schema, schema};
pub use version::PROTOCOL_VERSION;
