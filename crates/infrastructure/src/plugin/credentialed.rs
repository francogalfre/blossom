use std::time::Duration;

use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};

use super::network::Network;

pub(super) struct Credentialed<'reach> {
    pub(super) network: &'reach dyn Network,
    pub(super) header: &'reach (dyn Fn() -> Option<(String, String)> + Sync),
}

impl Network for Credentialed<'_> {
    fn fetch(
        &self,
        request: &NetworkRequest,
        is_local: bool,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        match (is_local, (self.header)()) {
            (false, Some((name, value))) => {
                let mut credentialed = request.clone();
                credentialed.headers.insert(name, value);
                self.network.fetch(&credentialed, is_local, time_limit)
            }
            _ => self.network.fetch(request, is_local, time_limit),
        }
    }
}
