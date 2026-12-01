use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Error};

use super::network::{MAXIMUM_BODY_SIZE, Network};

const USER_AGENT: &str = "blossom-plugin";
const CONTENT_TYPE: &str = "content-type";

pub(super) struct Internet;

#[derive(Debug)]
struct Vetting {
    is_local: bool,
}

impl Network for Internet {
    fn fetch(
        &self,
        request: &NetworkRequest,
        is_local: bool,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        let configuration = Agent::config_builder()
            .max_redirects(0)
            .proxy(None)
            .https_only(!is_local)
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .timeout_global(Some(time_limit))
            .build();
        let agent = Agent::with_parts(
            configuration,
            DefaultConnector::default(),
            Vetting { is_local },
        );

        let mut response = match &request.post {
            None => {
                let mut call = agent.get(&request.url);
                for (name, value) in &request.headers {
                    call = call.header(name, value);
                }
                call.call()
            }
            Some(post) => {
                let mut call = agent.post(&request.url);
                for (name, value) in &request.headers {
                    call = call.header(name, value);
                }
                call.header(CONTENT_TYPE, &post.content_type)
                    .send(post.body.as_str())
            }
        }
        .map_err(refusal)?;
        let body = response
            .body_mut()
            .with_config()
            .limit(MAXIMUM_BODY_SIZE)
            .read_to_string()
            .map_err(refusal)?;
        let headers = request
            .answer_headers
            .iter()
            .filter_map(|name| {
                let value = response.headers().get(name)?.to_str().ok()?;
                Some((name.clone(), value.to_owned()))
            })
            .collect();
        Ok(NetworkResponse {
            status: response.status().as_u16(),
            body,
            headers,
        })
    }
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
