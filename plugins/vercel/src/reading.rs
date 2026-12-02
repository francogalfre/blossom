use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use blossom_plugin::{MAXIMUM_INDICATOR_LENGTH, NetworkResponse, Refusal, network};

use crate::answer::{Answer, Refused};
use crate::deployment::Deployment;
use crate::scope::Scope;
use crate::state::State;

const FOUND: u16 = 200;
const REFUSED: [u16; 2] = [401, 403];
const LIMITED: u16 = 429;

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Reading {
    Listed(Vec<Deployment>),
    NeedsTheNetwork,
    NeedsItsToken,
    TokenRefused,
    RateLimited,
    TooLarge,
    Answered(u16),
    Unreachable,
    Unreadable,
    UnknownTeam,
}

impl Reading {
    pub(crate) fn now() -> Self {
        let Some(scope) = Scope::chosen() else {
            return Self::UnknownTeam;
        };
        match network::get(&scope.address(), BTreeMap::new()) {
            Err(Refusal::NotGranted) => Self::NeedsTheNetwork,
            Err(Refusal::TooLarge) => Self::TooLarge,
            Err(Refusal::NotAllowed | Refusal::Failed) => Self::Unreachable,
            Ok(response) => Self::answered(&response, scope.count),
        }
    }

    pub(crate) fn summary(&self) -> String {
        match self {
            Self::Listed(deployments) => summary(deployments),
            Self::NeedsTheNetwork => "Needs the network".to_owned(),
            Self::NeedsItsToken => "Needs its token".to_owned(),
            Self::TokenRefused => "Token refused".to_owned(),
            Self::RateLimited => "Rate limited".to_owned(),
            Self::TooLarge => "Answer too large".to_owned(),
            Self::Answered(status) => format!("Answered {status}"),
            Self::Unreachable => "Unreachable".to_owned(),
            Self::Unreadable => "Unreadable".to_owned(),
            Self::UnknownTeam => "Check its team".to_owned(),
        }
    }

    fn answered(response: &NetworkResponse, count: usize) -> Self {
        match response.status {
            FOUND => match serde_json::from_str::<Answer>(&response.body) {
                Ok(answer) => {
                    let mut deployments: Vec<Deployment> =
                        answer.deployments.into_iter().map(Deployment::of).collect();
                    deployments.sort_by_key(|deployment| Reverse(deployment.created_milliseconds));
                    deployments.truncate(count);
                    Self::Listed(deployments)
                }
                Err(_) => Self::Unreadable,
            },
            status if REFUSED.contains(&status) => {
                match serde_json::from_str::<Refused>(&response.body) {
                    Ok(refused) if refused.error.is_missing_token => Self::NeedsItsToken,
                    _ => Self::TokenRefused,
                }
            }
            LIMITED => Self::RateLimited,
            status => Self::Answered(status),
        }
    }
}

fn summary(deployments: &[Deployment]) -> String {
    let Some(latest) = deployments.first() else {
        return "No deployments".to_owned();
    };
    let counted = |state: State| {
        deployments
            .iter()
            .filter(|deployment| deployment.state == state)
            .count()
    };
    let mut seen = BTreeSet::new();
    let failed = deployments
        .iter()
        .filter(|deployment| seen.insert(deployment.project_identifier.as_str()))
        .filter(|deployment| deployment.state == State::Error)
        .count();
    let parts: Vec<String> = [
        (counted(State::Building), "building"),
        (counted(State::Queued), "queued"),
        (failed, "failed"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, word)| format!("{count} {word}"))
    .collect();
    match parts.first() {
        None => latest.state.label().to_owned(),
        Some(first) => Some(parts.join(", "))
            .filter(|joined| joined.len() <= MAXIMUM_INDICATOR_LENGTH)
            .unwrap_or_else(|| first.clone()),
    }
}
