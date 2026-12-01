use std::collections::BTreeSet;
use std::time::Duration;

use blossom_application::plugin::TIME_LIMIT;
use blossom_protocol::plugin::{NetworkPost, NetworkRequest, NetworkResponse, Refusal};
use serde::de::IgnoredAny;
use ureq::http::Uri;

pub(super) const MAXIMUM_BODY_SIZE: u64 = 1024 * 1024;
const SECURE_SCHEME: &str = "https";
const PLAIN_SCHEME: &str = "http";
const SECURE_PORT: u16 = 443;
pub(super) const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];
const TIME_TO_ANSWER: Duration = Duration::from_millis(250);
const MAXIMUM_ANSWER_HEADERS: usize = 16;
const MAXIMUM_ANSWER_HEADER_NAME_LENGTH: usize = 64;
const MAXIMUM_ANSWER_HEADER_VALUE_LENGTH: usize = 256;
const MAXIMUM_POST_SIZE: usize = 64 * 1024;
const POSTED_CONTENT_TYPES: [&str; 1] = ["application/json"];
pub(super) const CONTENT_TYPE: &str = "content-type";
const WITHHELD_ANSWER_HEADERS: [&str; 7] = [
    "set-cookie",
    "set-cookie2",
    "authorization",
    "proxy-authorization",
    "www-authenticate",
    "authentication-info",
    "x-api-key",
];
const FORBIDDEN_HEADERS: [&str; 17] = [
    "authorization",
    "x-api-key",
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
    "x-http-method",
    "x-http-method-override",
    "x-method-override",
];

pub trait Network: Send + Sync {
    fn fetch(
        &self,
        request: &NetworkRequest,
        is_local: bool,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal>;
}

pub(super) fn fetch(
    request: &NetworkRequest,
    hosts: &BTreeSet<String>,
    sends: &BTreeSet<String>,
    time_left: Option<Duration>,
    network: &dyn Network,
) -> Result<NetworkResponse, Refusal> {
    let is_local = allowed(request, hosts)?;
    if let Some(post) = &request.post {
        sendable(request, post, sends)?;
    }
    let time_limit = time_left
        .unwrap_or(TIME_LIMIT)
        .min(TIME_LIMIT)
        .saturating_sub(TIME_TO_ANSWER);
    if time_limit.is_zero() {
        return Err(Refusal::Failed);
    }
    let mut response = network.fetch(request, is_local, time_limit)?;
    if response.body.len() as u64 > MAXIMUM_BODY_SIZE {
        return Err(Refusal::TooLarge);
    }
    response.headers = response
        .headers
        .into_iter()
        .filter_map(|(name, value)| {
            let name = name.to_ascii_lowercase();
            let is_kept = request.answer_headers.contains(&name) && is_plain_header_value(&value);
            is_kept.then_some((name, value))
        })
        .collect();
    Ok(response)
}

fn allowed(request: &NetworkRequest, hosts: &BTreeSet<String>) -> Result<bool, Refusal> {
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

    let asks_for_plain_headers = request.answer_headers.len() <= MAXIMUM_ANSWER_HEADERS
        && request
            .answer_headers
            .iter()
            .all(|name| is_answer_header_name(name));

    let is_allowed = hosts.contains(&host)
        && (is_secure || is_plain_and_local)
        && names_itself
        && keeps_its_host
        && asks_for_plain_headers;
    is_allowed.then_some(is_local).ok_or(Refusal::NotAllowed)
}

fn sendable(
    request: &NetworkRequest,
    post: &NetworkPost,
    sends: &BTreeSet<String>,
) -> Result<(), Refusal> {
    let uri: Uri = request.url.parse().map_err(|_| Refusal::NotAllowed)?;
    let host = uri.host().ok_or(Refusal::NotAllowed)?.to_ascii_lowercase();
    let sets_its_type = request
        .headers
        .keys()
        .any(|name| name.eq_ignore_ascii_case(CONTENT_TYPE));
    let is_allowed = sends.contains(&host)
        && POSTED_CONTENT_TYPES.contains(&post.content_type.as_str())
        && !sets_its_type;
    if !is_allowed {
        return Err(Refusal::NotAllowed);
    }
    if post.body.len() > MAXIMUM_POST_SIZE {
        return Err(Refusal::TooLarge);
    }
    serde_json::from_str::<IgnoredAny>(&post.body).map_err(|_| Refusal::NotAllowed)?;
    Ok(())
}

fn is_answer_header_name(name: &str) -> bool {
    (1..=MAXIMUM_ANSWER_HEADER_NAME_LENGTH).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !WITHHELD_ANSWER_HEADERS.contains(&name)
}

fn is_plain_header_value(value: &str) -> bool {
    value.len() <= MAXIMUM_ANSWER_HEADER_VALUE_LENGTH
        && value
            .bytes()
            .all(|byte| byte == b' ' || byte.is_ascii_graphic())
}
