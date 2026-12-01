use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use ureq::Error;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::NextTimeout;

#[derive(Debug)]
pub(crate) struct Vetting {
    pub(crate) is_local: bool,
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
