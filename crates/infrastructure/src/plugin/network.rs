use std::collections::BTreeSet;
use std::time::Duration;

use blossom_application::plugin::TIME_LIMIT;
use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};
use ureq::http::Uri;

pub(super) const MAXIMUM_BODY_SIZE: u64 = 1024 * 1024;
const SECURE_SCHEME: &str = "https";
const PLAIN_SCHEME: &str = "http";
const SECURE_PORT: u16 = 443;
const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];
const FORBIDDEN_HEADERS: [&str; 12] = [
    "host",
    "connection",
    "content-length",
    "expect",
    "keep-alive",
    "proxy-authorization",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "via",
];

pub trait Network: Send + Sync {
    fn get(
        &self,
        request: &NetworkRequest,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal>;
}

pub(super) fn get(
    request: &NetworkRequest,
    hosts: &BTreeSet<String>,
    time_left: Option<Duration>,
    network: &dyn Network,
) -> Result<NetworkResponse, Refusal> {
    allowed(request, hosts)?;
    let time_limit = time_left.unwrap_or(TIME_LIMIT).min(TIME_LIMIT);
    let response = network.get(request, time_limit)?;
    if response.body.len() as u64 > MAXIMUM_BODY_SIZE {
        return Err(Refusal::TooLarge);
    }
    Ok(response)
}

pub(super) fn is_local(request: &NetworkRequest) -> bool {
    request
        .url
        .parse::<Uri>()
        .ok()
        .and_then(|uri| uri.host().map(str::to_ascii_lowercase))
        .is_some_and(|host| LOCAL_HOSTS.contains(&host.as_str()))
}

fn allowed(request: &NetworkRequest, hosts: &BTreeSet<String>) -> Result<(), Refusal> {
    let uri: Uri = request.url.parse().map_err(|_| Refusal::NotAllowed)?;
    let authority = uri.authority().ok_or(Refusal::NotAllowed)?;
    let host = authority.host().to_ascii_lowercase();
    let is_local = LOCAL_HOSTS.contains(&host.as_str());
    let is_secure = uri.scheme_str() == Some(SECURE_SCHEME)
        && authority.port_u16().is_none_or(|port| port == SECURE_PORT);
    let is_plain_and_local = uri.scheme_str() == Some(PLAIN_SCHEME) && is_local;
    let names_itself = !authority.as_str().contains('@');
    let keeps_its_host = request.headers.keys().all(|name| {
        !FORBIDDEN_HEADERS
            .iter()
            .any(|forbidden| name.eq_ignore_ascii_case(forbidden))
    });

    let is_allowed = hosts.contains(&host)
        && (is_secure || is_plain_and_local)
        && names_itself
        && keeps_its_host;
    is_allowed.then_some(()).ok_or(Refusal::NotAllowed)
}
