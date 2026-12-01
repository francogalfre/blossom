use std::collections::BTreeSet;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use blossom_application::plugin::TIME_LIMIT;
use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Error};

const MAXIMUM_BODY_SIZE: u64 = 1024 * 1024;
const SECURE_SCHEME: &str = "https";
const PLAIN_SCHEME: &str = "http";
const SECURE_PORT: u16 = 443;
const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];
const USER_AGENT: &str = "blossom-plugin";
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

#[derive(Debug)]
struct Vetting {
    is_local: bool,
}

impl Resolver for Vetting {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let resolved = DefaultResolver::default().resolve(uri, config, timeout)?;
        let is_reachable = |address: &SocketAddr| match self.is_local {
            true => address.ip().is_loopback(),
            false => is_public(address.ip()),
        };
        if resolved.iter().all(is_reachable) {
            Ok(resolved)
        } else {
            Err(Error::Io(io::Error::from(io::ErrorKind::PermissionDenied)))
        }
    }
}

pub(super) fn get(
    request: &NetworkRequest,
    hosts: &BTreeSet<String>,
    time_left: Option<Duration>,
) -> Result<NetworkResponse, Refusal> {
    let is_local = allowed(request, hosts)?;
    let configuration = Agent::config_builder()
        .max_redirects(0)
        .proxy(None)
        .https_only(!is_local)
        .http_status_as_error(false)
        .user_agent(USER_AGENT)
        .timeout_global(Some(time_left.unwrap_or(TIME_LIMIT).min(TIME_LIMIT)))
        .build();
    let agent = Agent::with_parts(
        configuration,
        DefaultConnector::default(),
        Vetting { is_local },
    );

    let mut call = agent.get(&request.url);
    for (name, value) in &request.headers {
        call = call.header(name, value);
    }
    let mut response = call.call().map_err(refusal)?;
    let body = response
        .body_mut()
        .with_config()
        .limit(MAXIMUM_BODY_SIZE)
        .read_to_string()
        .map_err(refusal)?;
    Ok(NetworkResponse {
        status: response.status().as_u16(),
        body,
    })
}

fn allowed(request: &NetworkRequest, hosts: &BTreeSet<String>) -> Result<bool, Refusal> {
    let uri: Uri = request.url.parse().map_err(|_| Refusal::NotAllowed)?;
    let authority = uri.authority().ok_or(Refusal::NotAllowed)?;
    let host = authority.host().to_ascii_lowercase();
    let is_local = is_local(&host);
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
    is_allowed.then_some(is_local).ok_or(Refusal::NotAllowed)
}

fn is_local(host: &str) -> bool {
    LOCAL_HOSTS.contains(&host)
}

fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_version_four(address),
        IpAddr::V6(address) => match address.to_ipv4_mapped() {
            Some(mapped) => is_public_version_four(mapped),
            None => is_public_version_six(address),
        },
    }
}

fn is_public_version_four(address: Ipv4Addr) -> bool {
    let [first, second, third, _] = address.octets();
    let is_shared = first == 100 && (64..128).contains(&second);
    let is_reserved_for_protocols = first == 192 && second == 0 && third == 0;
    let is_for_benchmarks = first == 198 && (18..20).contains(&second);
    let is_reserved = first >= 240;
    !(first == 0
        || address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_multicast()
        || address.is_broadcast()
        || address.is_documentation()
        || is_shared
        || is_reserved_for_protocols
        || is_for_benchmarks
        || is_reserved)
}

fn is_public_version_six(address: Ipv6Addr) -> bool {
    let [first, second, ..] = address.segments();
    let is_unique_local = first & 0xfe00 == 0xfc00;
    let is_link_local = first & 0xffc0 == 0xfe80;
    let is_documentation = first == 0x2001 && second == 0x0db8;
    let is_translated = first == 0x0064 && second == 0xff9b;
    let is_for_tunnels = first == 0x2002 || (first == 0x2001 && second == 0x0000);
    let [.., sixth, _, _] = address.segments();
    let carries_a_version_four_address =
        address.segments()[..4] == [0; 4] && matches!(sixth, 0 | 0xffff);
    !(address.is_loopback()
        || address.is_unspecified()
        || address.is_multicast()
        || is_unique_local
        || is_link_local
        || is_documentation
        || is_translated
        || is_for_tunnels
        || carries_a_version_four_address)
}

fn refusal(error: Error) -> Refusal {
    match error {
        Error::BodyExceedsLimit(_) => Refusal::TooLarge,
        Error::Io(error) if error.kind() == io::ErrorKind::PermissionDenied => Refusal::NotAllowed,
        Error::RequireHttpsOnly(_) => Refusal::NotAllowed,
        _ => Refusal::Failed,
    }
}
