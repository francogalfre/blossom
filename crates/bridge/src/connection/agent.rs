use blossom_application::connection;

use super::{Hooks, Installation};

#[derive(uniffi::Record)]
pub struct AgentConnection {
    pub installation: Installation,
    pub hooks: Hooks,
}

impl From<connection::AgentConnection> for AgentConnection {
    fn from(connection: connection::AgentConnection) -> Self {
        Self {
            installation: connection.installation.into(),
            hooks: connection.hooks.into(),
        }
    }
}
