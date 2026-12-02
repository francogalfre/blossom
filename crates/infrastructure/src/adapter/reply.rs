use std::collections::BTreeMap;

use blossom_application::outcome::Outcome;
use blossom_domain::request::Answer;
use blossom_protocol::elicitation::ElicitationResult;
use blossom_protocol::envelope::{JsonRpcVersion, Response};
use blossom_protocol::permission::{PermissionOutcome, PermissionResult};

use super::connection::Connection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Reply {
    Permission,
    Question { properties: Vec<String> },
}

impl Reply {
    pub(super) fn send(&self, connection: &Connection, wire_identifier: u64, outcome: &Outcome) {
        match self {
            Self::Permission => connection.send(&Response {
                jsonrpc: JsonRpcVersion::Two,
                id: wire_identifier,
                result: PermissionResult {
                    outcome: match outcome {
                        Outcome::Selected(option_identifier) => PermissionOutcome::Selected {
                            option_identifier: option_identifier.0.clone(),
                            note: None,
                        },
                        Outcome::Noted {
                            option_identifier,
                            note,
                        } => PermissionOutcome::Selected {
                            option_identifier: option_identifier.0.clone(),
                            note: Some(note.clone()),
                        },
                        Outcome::Answered(_) | Outcome::Cancelled => PermissionOutcome::Cancelled,
                    },
                },
            }),
            Self::Question { properties } => connection.send(&Response {
                jsonrpc: JsonRpcVersion::Two,
                id: wire_identifier,
                result: answered(properties, outcome),
            }),
        }
    }
}

fn answered(properties: &[String], outcome: &Outcome) -> ElicitationResult {
    let values: Vec<String> = match outcome {
        Outcome::Selected(option_identifier) => vec![option_identifier.0.clone()],
        Outcome::Answered(answers) => answers
            .iter()
            .map(|answer| match answer {
                Answer::Chosen(option_identifier) => option_identifier.0.clone(),
                Answer::Typed(text) => text.clone(),
            })
            .collect(),
        Outcome::Noted { .. } | Outcome::Cancelled => return ElicitationResult::Cancel,
    };
    if values.len() != properties.len() {
        return ElicitationResult::Cancel;
    }
    ElicitationResult::Accept {
        content: properties
            .iter()
            .cloned()
            .zip(values)
            .collect::<BTreeMap<_, _>>(),
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::request::OptionIdentifier;

    use super::*;

    #[test]
    fn answers_go_to_their_properties_in_order_whether_chosen_or_typed() {
        let properties = ["answer1".to_owned(), "answer2".to_owned()];
        let answers = Outcome::Answered(vec![
            Answer::Chosen(OptionIdentifier("2".to_owned())),
            Answer::Typed("users".to_owned()),
        ]);

        assert_eq!(
            answered(&properties, &answers),
            ElicitationResult::Accept {
                content: BTreeMap::from([
                    ("answer1".to_owned(), "2".to_owned()),
                    ("answer2".to_owned(), "users".to_owned()),
                ]),
            }
        );
        assert_eq!(
            answered(
                &properties[..1],
                &Outcome::Selected(OptionIdentifier("1".to_owned()))
            ),
            ElicitationResult::Accept {
                content: BTreeMap::from([("answer1".to_owned(), "1".to_owned())]),
            }
        );
    }

    #[test]
    fn an_answer_that_does_not_fit_the_properties_cancels() {
        let properties = ["answer1".to_owned(), "answer2".to_owned()];

        assert_eq!(
            answered(
                &properties,
                &Outcome::Selected(OptionIdentifier("1".to_owned()))
            ),
            ElicitationResult::Cancel
        );
        assert_eq!(
            answered(&properties, &Outcome::Cancelled),
            ElicitationResult::Cancel
        );
    }
}
