use std::collections::HashMap;
use std::sync::Arc;

use blossom_domain::request::RequestIdentifier;

use super::connection::Connection;
use super::reply::Reply;

#[derive(Default)]
pub(super) struct Origins {
    by_request: HashMap<RequestIdentifier, Origin>,
    minted_count: u64,
}

pub(super) struct Origin {
    pub connection: Arc<Connection>,
    pub wire_identifier: u64,
    pub reply: Reply,
}

impl Origins {
    pub(super) fn remember(
        &mut self,
        connection: &Arc<Connection>,
        wire_identifier: u64,
        reply: Reply,
    ) -> RequestIdentifier {
        self.minted_count += 1;
        let request_identifier = RequestIdentifier(self.minted_count.to_string());
        self.by_request.insert(
            request_identifier.clone(),
            Origin {
                connection: Arc::clone(connection),
                wire_identifier,
                reply,
            },
        );
        request_identifier
    }

    pub(super) fn find(
        &self,
        connection: &Arc<Connection>,
        wire_identifier: u64,
    ) -> Option<RequestIdentifier> {
        self.by_request
            .iter()
            .find(|(_, origin)| {
                Arc::ptr_eq(&origin.connection, connection)
                    && origin.wire_identifier == wire_identifier
            })
            .map(|(request_identifier, _)| request_identifier.clone())
    }

    pub(super) fn take(&mut self, request_identifier: &RequestIdentifier) -> Option<Origin> {
        self.by_request.remove(request_identifier)
    }

    pub(super) fn forget(&mut self, connection: &Arc<Connection>) -> Vec<RequestIdentifier> {
        self.by_request
            .extract_if(|_, origin| Arc::ptr_eq(&origin.connection, connection))
            .map(|(request_identifier, _)| request_identifier)
            .collect()
    }
}
