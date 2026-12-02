use std::collections::BTreeMap;

use blossom_plugin::{Refusal, network};

use crate::answer::Answer;
use crate::checks::Checks;
use crate::group::Group;
use crate::scope::Scope;

pub(crate) const HOST: &str = "api.github.com";
const ENDPOINT: &str = "https://api.github.com/graphql";
const JSON: &str = "application/json";
const QUERY: &str = "query($waiting: String!, $yours: String!) { waiting: search(query: $waiting, type: ISSUE, first: 20) { issueCount nodes { ... on PullRequest { number title updatedAt isDraft repository { nameWithOwner } } } } yours: search(query: $yours, type: ISSUE, first: 20) { issueCount nodes { ... on PullRequest { number title updatedAt isDraft reviewDecision statusCheckRollup { state } repository { nameWithOwner } } } } }";
const WAITING: &str = "is:pr is:open archived:false review-requested:@me sort:updated-desc";
const YOURS: &str = "is:pr is:open archived:false author:@me sort:updated-desc";
const FOUND: u16 = 200;
const UNAUTHORIZED: u16 = 401;
const LIMITED: [u16; 2] = [403, 429];
const LARGEST_COUNT: u64 = 999;

pub(crate) enum Reading {
    Listed { waiting: Group, yours: Group },
    NeedsTheNetwork,
    NeedsItsToken,
    NeedsAScope,
    RateLimited,
    Refused,
    Unreachable,
    Unreadable,
}

impl Reading {
    pub(crate) fn now() -> Self {
        let qualifiers = match Scope::chosen() {
            Scope::Everywhere => String::new(),
            Scope::Within(qualifiers) => format!(" {}", qualifiers.join(" ")),
            Scope::Unusable => return Self::NeedsAScope,
        };
        let body = serde_json::json!({
            "query": QUERY,
            "variables": {
                "waiting": format!("{WAITING}{qualifiers}"),
                "yours": format!("{YOURS}{qualifiers}"),
            },
        })
        .to_string();
        match network::post(ENDPOINT, BTreeMap::new(), JSON, &body) {
            Err(Refusal::NotGranted | Refusal::NotAllowed) => Self::NeedsTheNetwork,
            Err(Refusal::TooLarge) => Self::Unreadable,
            Err(Refusal::Failed) => Self::Unreachable,
            Ok(response) if response.status == FOUND => {
                match serde_json::from_str::<Answer>(&response.body) {
                    Ok(Answer { data: Some(data) }) => Self::Listed {
                        waiting: Group::of(data.waiting),
                        yours: Group::of(data.yours),
                    },
                    Ok(Answer { data: None }) => Self::Refused,
                    Err(_) => Self::Unreadable,
                }
            }
            Ok(response) if response.status == UNAUTHORIZED => Self::NeedsItsToken,
            Ok(response) if LIMITED.contains(&response.status) => Self::RateLimited,
            Ok(_) => Self::Unreachable,
        }
    }

    pub(crate) fn is_limited(&self) -> bool {
        matches!(self, Self::RateLimited | Self::Refused)
    }

    pub(crate) fn summary(&self) -> String {
        match self {
            Self::Listed { waiting, yours } => {
                let to_review = match waiting.total {
                    0 => "Nothing to review".to_owned(),
                    total => format!("{} to review", counted(total)),
                };
                let failing = yours
                    .pulls
                    .iter()
                    .filter(|pull| pull.checks == Some(Checks::Failing))
                    .count();
                let more = if yours.has_more_than(yours.pulls.len()) {
                    "+"
                } else {
                    ""
                };
                match failing {
                    0 => to_review,
                    failing => format!("{to_review}, {failing}{more} failing"),
                }
            }
            Self::NeedsTheNetwork => "Needs the network".to_owned(),
            Self::NeedsItsToken => "Needs its token".to_owned(),
            Self::NeedsAScope => "Check its setting".to_owned(),
            Self::RateLimited => "Rate limited".to_owned(),
            Self::Refused => "Refused by GitHub".to_owned(),
            Self::Unreachable => "Unreachable".to_owned(),
            Self::Unreadable => "Unreadable".to_owned(),
        }
    }
}

pub(crate) fn counted(total: u64) -> String {
    match total > LARGEST_COUNT {
        true => format!("{LARGEST_COUNT}+"),
        false => total.to_string(),
    }
}
