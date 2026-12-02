use std::collections::HashMap;
use std::sync::Arc;

use blossom_domain::agent::AgentIdentifier;

use super::connection::Connection;

#[derive(Default)]
pub(super) struct Readings {
    pending: HashMap<u64, Reading>,
    minted_count: u64,
}

struct Reading {
    connection: Arc<Connection>,
    agent_identifier: AgentIdentifier,
}

impl Readings {
    pub(super) fn begin(
        &mut self,
        connection: &Arc<Connection>,
        agent_identifier: AgentIdentifier,
    ) -> u64 {
        self.minted_count += 1;
        self.pending.insert(
            self.minted_count,
            Reading {
                connection: Arc::clone(connection),
                agent_identifier,
            },
        );
        self.minted_count
    }

    pub(super) fn finish(
        &mut self,
        connection: &Arc<Connection>,
        wire_identifier: u64,
    ) -> Option<AgentIdentifier> {
        let is_of_the_connection = self
            .pending
            .get(&wire_identifier)
            .is_some_and(|reading| Arc::ptr_eq(&reading.connection, connection));
        is_of_the_connection
            .then(|| self.pending.remove(&wire_identifier))
            .flatten()
            .map(|reading| reading.agent_identifier)
    }

    pub(super) fn forget(&mut self, connection: &Arc<Connection>) {
        self.pending
            .retain(|_, reading| !Arc::ptr_eq(&reading.connection, connection));
    }
}
