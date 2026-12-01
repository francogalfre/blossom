use std::collections::BTreeMap;

use blossom_plugin::{MAXIMUM_INDICATOR_LENGTH, MAXIMUM_TEXT_LENGTH, Refusal, network, text};

use crate::answer::Answer;

pub(crate) const HOST: &str = "api.linear.app";
const ENDPOINT: &str = "https://api.linear.app/graphql";
const JSON: &str = "application/json";
const QUERY: &str = "query { viewer { assignedIssues(first: 50, filter: { state: { type: { nin: [\"completed\", \"canceled\"] } } }) { nodes { identifier title } pageInfo { hasNextPage } } } }";
const FOUND: u16 = 200;
const REFUSED: [u16; 3] = [400, 401, 403];

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Reading {
    Assigned {
        issues: Vec<(String, String)>,
        has_more: bool,
    },
    NeedsTheNetwork,
    NeedsItsToken,
    Unreachable,
    Unreadable,
}

impl Reading {
    pub(crate) fn now() -> Self {
        let body = serde_json::json!({ "query": QUERY }).to_string();
        match network::post(ENDPOINT, BTreeMap::new(), JSON, &body) {
            Err(Refusal::NotGranted) => Self::NeedsTheNetwork,
            Err(Refusal::NotAllowed) => Self::NeedsTheNetwork,
            Err(Refusal::TooLarge) => Self::Unreadable,
            Err(Refusal::Failed) => Self::Unreachable,
            Ok(response) => {
                let answer = serde_json::from_str::<Answer>(&response.body).ok();
                match answer {
                    Some(Answer {
                        data: Some(data),
                        errors: None,
                    }) if response.status == FOUND => {
                        let connection = data.viewer.assigned_issues;
                        Self::Assigned {
                            issues: connection
                                .nodes
                                .into_iter()
                                .filter_map(|issue| {
                                    Some((
                                        text::line(&issue.identifier, MAXIMUM_INDICATOR_LENGTH)?,
                                        text::line(&issue.title, MAXIMUM_TEXT_LENGTH)?,
                                    ))
                                })
                                .collect(),
                            has_more: connection.page_info.has_next_page,
                        }
                    }
                    _ if REFUSED.contains(&response.status) => Self::NeedsItsToken,
                    Some(Answer {
                        data: None,
                        errors: Some(_),
                    }) => Self::NeedsItsToken,
                    _ => Self::Unreadable,
                }
            }
        }
    }

    pub(crate) fn summary(&self) -> String {
        match self {
            Self::Assigned { issues, has_more } => {
                format!("{}{}", issues.len(), if *has_more { "+" } else { "" })
            }
            Self::NeedsTheNetwork => "Needs the network".to_owned(),
            Self::NeedsItsToken => "Needs its token".to_owned(),
            Self::Unreachable => "Unreachable".to_owned(),
            Self::Unreadable => "Unreadable".to_owned(),
        }
    }
}
