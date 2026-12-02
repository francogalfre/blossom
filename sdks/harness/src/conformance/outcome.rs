use std::collections::BTreeSet;

use blossom_application::plugin::{Answer, PluginFailure, Question};
use blossom_protocol::plugin::NetworkRequest;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Outcome {
    pub(super) answers: Vec<(Question, Result<Answer, PluginFailure>)>,
    pub(super) requests: Vec<NetworkRequest>,
    pub(super) alarm: Option<u64>,
    pub(super) kept: String,
}

impl Outcome {
    pub(super) fn requests_outside(&self, hosts: &BTreeSet<String>) -> Vec<&NetworkRequest> {
        self.requests
            .iter()
            .filter(|request| !hosts.contains(&host(&request.url)))
            .collect()
    }
}

pub(super) fn host(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let named = authority
        .rsplit_once('@')
        .map_or(authority, |(_, named)| named);
    named
        .split(':')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}
