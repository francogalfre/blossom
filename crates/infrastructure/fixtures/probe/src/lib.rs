#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    Block, CONTRACT_VERSION, Command, Contributions, CredentialKind, CredentialPermission,
    FilesPermission, FolderEntry, FolderPermission, Indicator, MAXIMUM_TEXT_LENGTH,
    NetworkPermission, Panel, Permissions, Plugin, PluginManifest, Refusal, Row, Setting, clock,
    files, network, settings, text,
};

const READ: &str = "read";
const LIST: &str = "list";
const FETCH: &str = "fetch";
const PANIC: &str = "panic";
const REREAD: &str = "reread";
const NOW: &str = "now";
const HEADERS: &str = "headers";
const FOLDER: &str = "folder";
const SETTINGS: &str = "settings";
const POST: &str = "post";
const CREDENTIAL: &str = "credential";
const READING_ENDPOINT: &str = "https://api.example.com/whoami";
const QUERY: &str = r#"{"query":"{ viewer { name } }"}"#;
const JSON: &str = "application/json";
const LARGEST_POST: usize = 64 * 1024;
const CHOSEN_NOTES: &str = "@work/notes.txt";
const ASKED_HEADERS: [&str; 5] = [
    "x-ratelimit-remaining",
    "x-long",
    "x-foreign",
    "x-twice",
    "x-missing",
];
const BULKY: &str = "~/granted/bulky.txt";
const REREAD_COUNT: usize = 20;
const ENDPOINT: &str = "~/granted/endpoint.txt";
const UNREACHABLE_ENDPOINT: &str = "http://127.0.0.1:9/";
const GRANTED_HOST: &str = "127.0.0.1";
const SENDING_HOST: &str = "api.example.com";
const SENDING_ENDPOINT: &str = "https://api.example.com/graphql";
const OTHER_NAME_OF_THE_HOST: &str = "localhost";
const TRIED_FOLDERS: [&str; 6] = [
    "~/granted",
    "~/granted/nested",
    "~/granted/../",
    "~/granted/linked",
    "~/granted/endpoint.txt",
    "~/",
];
const TRIED_PATHS: [&str; 8] = [
    ENDPOINT,
    "~/secret.txt",
    "~/granted/../secret.txt",
    "~/granted/link.txt",
    "~/granted/large.txt",
    "~/granted",
    "/etc/hosts",
    "granted/endpoint.txt",
];

#[derive(Default)]
struct Probe {
    calls: u32,
}

impl Plugin for Probe {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Probe".to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: [
                    READ, LIST, FETCH, PANIC, REREAD, NOW, HEADERS, FOLDER, SETTINGS,
                ]
                .into_iter()
                .map(|identifier| Command {
                    command_identifier: identifier.to_owned(),
                    title: identifier.to_owned(),
                })
                .collect(),
                has_panel: false,
            },
            permissions: Permissions {
                network: Some(NetworkPermission {
                    hosts: vec![GRANTED_HOST.to_owned(), SENDING_HOST.to_owned()],
                    sends: vec![SENDING_HOST.to_owned()],
                    credentials: vec![CredentialPermission {
                        host: SENDING_HOST.to_owned(),
                        kind: CredentialKind::Bearer,
                    }],
                    sends_with_credential: vec![SENDING_HOST.to_owned()],
                }),
                files: Some(FilesPermission {
                    paths: vec!["~/granted".to_owned()],
                    folders: vec![FolderPermission {
                        name: "work".to_owned(),
                        title: "Work".to_owned(),
                    }],
                }),
            },
            settings: vec![Setting {
                key: "place".to_owned(),
                title: "Place".to_owned(),
                help: Some("A city".to_owned()),
                default: "Lisbon".to_owned(),
            }],
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: "Calls".to_owned(),
            value: self.calls.to_string(),
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        self.calls += 1;
        let rows = match command_identifier {
            READ => TRIED_PATHS
                .into_iter()
                .map(|path| row(path, files::read_text(path)))
                .collect(),
            LIST => TRIED_FOLDERS
                .into_iter()
                .map(|path| row(path, files::entries(path).map(names)))
                .collect(),
            FETCH => fetched(),
            PANIC => panic!("the probe was asked to panic"),
            REREAD => vec![row(BULKY, reread())],
            NOW => vec![row(NOW, told())],
            HEADERS => answered_headers(),
            POST => posted(),
            CREDENTIAL => credentialed(),
            FOLDER => vec![row(FOLDER, files::read_text(CHOSEN_NOTES))],
            SETTINGS => vec![row(
                SETTINGS,
                settings::values().map(|values| {
                    values
                        .into_iter()
                        .map(|(key, value)| format!("{key}={value}"))
                        .collect::<Vec<_>>()
                        .join(" ")
                }),
            )],
            _ => Vec::new(),
        };
        Some(Panel {
            title: "Probe".to_owned(),
            subtitle: None,
            blocks: vec![Block::Rows { rows }],
        })
    }
}

fn answered_headers() -> Vec<Row> {
    let endpoint = files::read_text(ENDPOINT)
        .map(|endpoint| format!("{}headers", endpoint.trim()))
        .unwrap_or_else(|_| UNREACHABLE_ENDPOINT.to_owned());
    let seventeen: Vec<String> = (0..17).map(|index| format!("x-{index}")).collect();
    let seventeen: Vec<&str> = seventeen.iter().map(String::as_str).collect();
    [
        ("asked", ASKED_HEADERS.as_slice()),
        ("cookie", ["set-cookie"].as_slice()),
        ("capital", ["X-Ratelimit-Remaining"].as_slice()),
        ("seventeen", seventeen.as_slice()),
    ]
    .into_iter()
    .map(|(title, names)| {
        let response = network::get_answering(&endpoint, BTreeMap::new(), names).map(|response| {
            response
                .headers
                .into_iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join(" ")
        });
        row(title, response)
    })
    .collect()
}

fn credentialed() -> Vec<Row> {
    let forged = BTreeMap::from([("authorization".to_owned(), "Bearer forged".to_owned())]);
    let answered = |response: Result<blossom_plugin::NetworkResponse, Refusal>| {
        response.map(|response| format!("{} {}", response.status, response.body))
    };
    vec![
        row(
            "read",
            answered(network::get(READING_ENDPOINT, BTreeMap::new())),
        ),
        row(
            "posted",
            answered(network::post(
                SENDING_ENDPOINT,
                BTreeMap::new(),
                JSON,
                QUERY,
            )),
        ),
        row("forged", answered(network::get(READING_ENDPOINT, forged))),
        row(
            "echoed",
            answered(network::get_answering(
                READING_ENDPOINT,
                BTreeMap::new(),
                &["authorization"],
            )),
        ),
    ]
}

fn posted() -> Vec<Row> {
    let typed = BTreeMap::from([("content-type".to_owned(), JSON.to_owned())]);
    let large = "x".repeat(LARGEST_POST + 1);
    [
        ("posted", BTreeMap::new(), JSON, QUERY),
        ("plain", BTreeMap::new(), "text/plain", QUERY),
        ("typed", typed, JSON, QUERY),
        ("large", BTreeMap::new(), JSON, large.as_str()),
        ("broken", BTreeMap::new(), JSON, "{"),
    ]
    .into_iter()
    .map(|(title, headers, content_type, body)| {
        let response = network::post(SENDING_ENDPOINT, headers, content_type, body)
            .map(|response| format!("{} {}", response.status, response.body));
        row(title, response)
    })
    .collect()
}

fn told() -> Result<String, Refusal> {
    let first = clock::now()?;
    let second = clock::now()?;
    Ok(format!(
        "{} {} {}",
        first.seconds, second.seconds, first.offset_seconds
    ))
}

fn reread() -> Result<String, Refusal> {
    for _ in 0..REREAD_COUNT {
        files::read_text(BULKY)?;
    }
    Ok(format!("read {REREAD_COUNT} times"))
}

fn fetched() -> Vec<Row> {
    let endpoint = files::read_text(ENDPOINT)
        .map(|endpoint| endpoint.trim().to_owned())
        .unwrap_or_else(|_| UNREACHABLE_ENDPOINT.to_owned());
    let elsewhere = endpoint.replace(GRANTED_HOST, OTHER_NAME_OF_THE_HOST);
    let insecure = endpoint.replace(GRANTED_HOST, "example.com");
    let disguised = endpoint.replace("http://", "http://example.com@");
    [
        ("granted", endpoint),
        ("elsewhere", elsewhere),
        ("insecure", insecure),
        ("disguised", disguised),
    ]
    .into_iter()
    .map(|(title, url)| {
        let response = network::get(&url, BTreeMap::new())
            .map(|response| format!("{} {}", response.status, response.body));
        row(title, response)
    })
    .collect()
}

fn names(entries: Vec<FolderEntry>) -> String {
    entries
        .into_iter()
        .map(|entry| format!("{}:{:?}", entry.name, entry.kind))
        .collect::<Vec<_>>()
        .join(" ")
}

fn row(title: &str, outcome: Result<String, Refusal>) -> Row {
    let value = match outcome {
        Ok(text) => format!("ok: {}", text.trim()),
        Err(refusal) => format!("refused: {refusal:?}"),
    };
    Row {
        title: title.to_owned(),
        subtitle: None,
        value: text::line(&value, MAXIMUM_TEXT_LENGTH),
    }
}

blossom_plugin::plugin!(Probe);
