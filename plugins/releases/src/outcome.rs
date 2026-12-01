use std::collections::BTreeMap;

use blossom_plugin::{NetworkResponse, Refusal, network};

use crate::budget::Budget;
use crate::release::Release;
use crate::tool::Tool;

const FOUND: u16 = 200;
const NOT_FOUND: u16 = 404;
const LIMITED: [u16; 2] = [403, 429];
const ACCEPTED: &str = "application/vnd.github+json";

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    Released {
        version: String,
        date: Option<String>,
    },
    NoRelease,
    RateLimited,
    Unreachable,
    Unreadable,
    NotChecked,
}

impl Outcome {
    pub(crate) fn of(tool: &Tool) -> (Self, Option<Budget>) {
        let headers = BTreeMap::from([("accept".to_owned(), ACCEPTED.to_owned())]);
        let answered = network::get_answering(&tool.address(), headers, &Budget::HEADERS);
        let budget = answered.as_ref().ok().and_then(Budget::of);
        (Self::answered(answered), budget)
    }

    fn answered(answered: Result<NetworkResponse, Refusal>) -> Self {
        match answered {
            Err(Refusal::NotGranted) => Self::NotChecked,
            Err(Refusal::TooLarge) => Self::Unreadable,
            Err(_) => Self::Unreachable,
            Ok(response) if response.status == FOUND => {
                serde_json::from_str::<Release>(&response.body)
                    .ok()
                    .and_then(|release| {
                        Some(Self::Released {
                            version: release.version()?,
                            date: release.date(),
                        })
                    })
                    .unwrap_or(Self::Unreadable)
            }
            Ok(response) if response.status == NOT_FOUND => Self::NoRelease,
            Ok(response) if LIMITED.contains(&response.status) => Self::RateLimited,
            Ok(_) => Self::Unreachable,
        }
    }

    pub(crate) fn stops_the_reading(&self) -> bool {
        matches!(self, Self::RateLimited | Self::NotChecked)
    }

    pub(crate) fn label(&self) -> &str {
        match self {
            Self::Released { version, .. } => version,
            Self::NoRelease => "No release",
            Self::RateLimited => "Rate limited",
            Self::Unreachable => "Unreachable",
            Self::Unreadable => "Unreadable",
            Self::NotChecked => "Not checked",
        }
    }
}
