use std::collections::BTreeMap;

use blossom_plugin::{Refusal, network};
use serde::Deserialize;

use crate::dependency::major;
use crate::stop::Stop;

pub(crate) const HOST: &str = "registry.npmjs.org";
const FOUND: u16 = 200;
const NOT_FOUND: u16 = 404;
const LIMITED: u16 = 429;
const LONGEST_VERSION: usize = 32;

pub(crate) enum Lookup {
    Found { version: String, major: u64 },
    Unknown,
}

#[derive(Deserialize)]
struct Latest {
    version: String,
}

impl Lookup {
    pub(crate) fn of(name: &str) -> Result<Self, Stop> {
        let headers = BTreeMap::from([("accept".to_owned(), "application/json".to_owned())]);
        let response = match network::get(&format!("https://{HOST}/{name}/latest"), headers) {
            Ok(response) => response,
            Err(Refusal::NotGranted) => return Err(Stop::NotGranted),
            Err(Refusal::TooLarge) => return Ok(Self::Unknown),
            Err(_) => return Err(Stop::Unreachable),
        };
        match response.status {
            FOUND => Ok(serde_json::from_str::<Latest>(&response.body)
                .ok()
                .filter(|latest| {
                    latest.version.len() <= LONGEST_VERSION
                        && latest.version.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+')
                        })
                })
                .and_then(|latest| {
                    Some(Self::Found {
                        major: major(&latest.version)?,
                        version: latest.version,
                    })
                })
                .unwrap_or(Self::Unknown)),
            NOT_FOUND => Ok(Self::Unknown),
            LIMITED => Err(Stop::RateLimited),
            _ => Err(Stop::Unreachable),
        }
    }
}
