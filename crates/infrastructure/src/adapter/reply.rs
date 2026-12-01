use std::collections::BTreeMap;

use blossom_application::outcome::Outcome;
use blossom_protocol::elicitation::ElicitationResult;
use blossom_protocol::envelope::{JsonRpcVersion, Response};
use blossom_protocol::permission::{PermissionOutcome, PermissionResult};

use super::connection::Connection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Reply {
    Permission,
    Question { property: String },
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
                        },
                        Outcome::Cancelled => PermissionOutcome::Cancelled,
                    },
                },
            }),
            Self::Question { property } => connection.send(&Response {
                jsonrpc: JsonRpcVersion::Two,
                id: wire_identifier,
                result: match outcome {
                    Outcome::Selected(option_identifier) => ElicitationResult::Accept {
                        content: BTreeMap::from([(property.clone(), option_identifier.0.clone())]),
                    },
                    Outcome::Cancelled => ElicitationResult::Cancel,
                },
            }),
        }
    }
}
