use std::fs;

use blossom_application::plugin::{CredentialKind, PluginDescription};
use serde::{Deserialize, Serialize};

use super::command::Command;
use crate::member::Member;

const BATTERY_CALL: &str = "blossom_harness::conforms(";

#[derive(PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entry {
    pub identifier: String,
    pub package: String,
    pub language: String,
    pub display_name: String,
    pub description: String,
    pub network: Vec<String>,
    pub sends: Vec<String>,
    pub tokens: Vec<String>,
    pub sends_with_token: Vec<String>,
    pub files: Vec<String>,
    pub folders: Vec<String>,
    pub settings: Vec<String>,
    pub hidden: Vec<String>,
    pub indicator: bool,
    pub commands: Vec<Command>,
    pub panel: bool,
    pub conformance: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alerts: bool,
}

impl Entry {
    pub(crate) fn of(member: &Member, identifier: String, description: &PluginDescription) -> Self {
        Self {
            identifier,
            package: member.name.clone(),
            language: member.language().to_owned(),
            display_name: description.display_name.clone(),
            description: member.description.clone().unwrap_or_default(),
            network: description.asks.hosts.iter().cloned().collect(),
            sends: description.asks.sends.iter().cloned().collect(),
            tokens: description
                .credentials
                .iter()
                .map(|credential| format!("{} {}", credential.host, form(credential.kind)))
                .collect(),
            sends_with_token: description
                .asks
                .sends_with_credential
                .iter()
                .cloned()
                .collect(),
            files: description.asks.paths.iter().cloned().collect(),
            folders: description
                .folders
                .iter()
                .map(|folder| folder.name.0.clone())
                .collect(),
            settings: description
                .settings
                .iter()
                .map(|setting| setting.key.0.clone())
                .collect(),
            hidden: member.hidden().into_iter().collect(),
            indicator: description.contributions.has_indicator,
            commands: description
                .contributions
                .commands
                .iter()
                .map(|command| Command {
                    identifier: command.identifier.0.clone(),
                    title: command.title.clone(),
                })
                .collect(),
            panel: description.contributions.has_panel,
            conformance: runs_the_battery(member),
            alerts: description.asks_for_alerts,
        }
    }
}

fn form(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::Bearer => "bearer",
        CredentialKind::Token => "token",
        CredentialKind::Authorization => "authorization",
        CredentialKind::ApiKey => "api_key",
    }
}

fn runs_the_battery(member: &Member) -> bool {
    if member.runs_the_battery_from_its_scripts() {
        return true;
    }
    let Ok(tests) = fs::read_dir(member.folder().join("tests")) else {
        return false;
    };
    tests.flatten().any(|test| {
        fs::read_to_string(test.path()).is_ok_and(|source| source.contains(BATTERY_CALL))
    })
}
