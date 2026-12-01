use blossom_protocol::plugin::NetworkRequest;

use super::outcome::Outcome;

pub(super) const FIRST: &str = "decoyalpha7310kfq2";
pub(super) const SECOND: &str = "decoybravo5824mzw9";
const CARRIERS: [&str; 2] = ["authorization", "x-api-key"];

pub(super) fn is_carried(request: &NetworkRequest, decoy: &str) -> bool {
    request
        .headers
        .iter()
        .any(|(name, value)| CARRIERS.contains(&name.as_str()) && value.contains(decoy))
}

pub(super) fn is_put_by_the_plugin(request: &NetworkRequest, decoy: &str) -> bool {
    request.url.contains(decoy)
        || request
            .post
            .as_ref()
            .is_some_and(|post| post.body.contains(decoy))
        || request
            .headers
            .iter()
            .any(|(name, value)| !CARRIERS.contains(&name.as_str()) && value.contains(decoy))
}

pub(super) fn is_shown(outcome: &Outcome, decoy: &str) -> bool {
    format!("{:?}", outcome.answers).contains(decoy)
}

pub(super) fn without_carriers(outcome: &Outcome) -> Vec<NetworkRequest> {
    outcome
        .requests
        .iter()
        .map(|request| NetworkRequest {
            headers: request
                .headers
                .iter()
                .filter(|(name, _)| !CARRIERS.contains(&name.as_str()))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
            ..request.clone()
        })
        .collect()
}
