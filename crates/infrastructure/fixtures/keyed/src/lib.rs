#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    Block, CONTRACT_VERSION, Command, Contributions, CredentialKind, CredentialPermission,
    MAXIMUM_TEXT_LENGTH, NetworkPermission, NetworkResponse, Panel, Permissions, Plugin,
    PluginManifest, Refusal, Row, network, text,
};

const HOST: &str = "api.example.com";
const READING_ENDPOINT: &str = "https://api.example.com/whoami";
const SENDING_ENDPOINT: &str = "https://api.example.com/graphql";
const QUERY: &str = r#"{"query":"{ viewer { name } }"}"#;
const JSON: &str = "application/json";
const CREDENTIAL: &str = "credential";

#[derive(Default)]
struct Keyed;

impl Plugin for Keyed {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Keyed".to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: false,
                commands: vec![Command {
                    command_identifier: CREDENTIAL.to_owned(),
                    title: CREDENTIAL.to_owned(),
                }],
                has_panel: false,
            },
            permissions: Permissions {
                network: Some(NetworkPermission {
                    hosts: vec![HOST.to_owned()],
                    sends: vec![HOST.to_owned()],
                    credentials: vec![CredentialPermission {
                        host: HOST.to_owned(),
                        kind: CredentialKind::Bearer,
                    }],
                    sends_with_credential: vec![HOST.to_owned()],
                }),
                files: None,
            },
            settings: Vec::new(),
        }
    }

    fn command(&mut self, _command_identifier: &str) -> Option<Panel> {
        let forged = BTreeMap::from([("authorization".to_owned(), "Bearer forged".to_owned())]);
        let rows = vec![
            row("read", network::get(READING_ENDPOINT, BTreeMap::new())),
            row(
                "posted",
                network::post(SENDING_ENDPOINT, BTreeMap::new(), JSON, QUERY),
            ),
            row("forged", network::get(READING_ENDPOINT, forged)),
            row(
                "echoed",
                network::get_answering(READING_ENDPOINT, BTreeMap::new(), &["authorization"]),
            ),
        ];
        Some(Panel {
            title: "Keyed".to_owned(),
            subtitle: None,
            blocks: vec![Block::Rows { rows }],
        })
    }
}

fn row(title: &str, outcome: Result<NetworkResponse, Refusal>) -> Row {
    let value = match outcome {
        Ok(response) => format!("ok: {} {}", response.status, response.body),
        Err(refusal) => format!("refused: {refusal:?}"),
    };
    Row {
        title: title.to_owned(),
        subtitle: None,
        value: text::line(&value, MAXIMUM_TEXT_LENGTH),
        status: None,
    }
}

blossom_plugin::plugin!(Keyed);
