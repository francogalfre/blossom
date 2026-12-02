use super::{DiagnosticContext, diagnostic};
use crate::adapter::{Adapter, AdapterStatus, StopReason};
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::package::PackageIdentifier;
use crate::plugin::{
    FolderName, InstalledPlugin, PluginFailure, PluginIdentifier, PluginSettings, PluginStatus,
    SettingKey,
};
use crate::state::NotchState;

fn context() -> DiagnosticContext {
    DiagnosticContext {
        identity: "Blossom".to_owned(),
        version: "0.1.0".to_owned(),
        commit: "072a809bf13f".to_owned(),
        system_version: "26.3.0".to_owned(),
        model: "Mac15,6".to_owned(),
    }
}

fn state() -> NotchState {
    let mut own = Adapter::new(
        1,
        ConfiguredAdapter {
            source: AdapterSource::Command(AdapterCommand {
                program: "/Users/person/bin/secret-agent".to_owned(),
                arguments: vec!["--project".to_owned(), "/Users/person/acme".to_owned()],
            }),
            is_enabled: true,
            acting_agents: Vec::new(),
        },
    );
    own.display_name = Some("Acme helper".to_owned());
    own.status = AdapterStatus::Stopped(StopReason::CommandNotFound);
    let claude = Adapter::new(
        2,
        ConfiguredAdapter {
            source: AdapterSource::Package {
                identifier: PackageIdentifier("claude".to_owned()),
                arguments: vec!["/Users/person/acme".to_owned()],
            },
            is_enabled: false,
            acting_agents: Vec::new(),
        },
    );
    let typed = Adapter::new(
        3,
        ConfiguredAdapter {
            source: AdapterSource::Package {
                identifier: PackageIdentifier("/Users/person/acme\nsecret".to_owned()),
                arguments: Vec::new(),
            },
            is_enabled: false,
            acting_agents: Vec::new(),
        },
    );
    let mut state = NotchState {
        adapters: vec![own, claude, typed],
        ..NotchState::default()
    };
    state.plugins.installed.push(InstalledPlugin::new(
        PluginIdentifier("notes".to_owned()),
        PluginStatus::Failed(PluginFailure::Unreadable(
            "/Users/person/acme/notes.wasm".to_owned(),
        )),
    ));
    let mut settings = PluginSettings {
        is_enabled: true,
        ..PluginSettings::default()
    };
    settings.granted.hosts.insert("acme.example".to_owned());
    settings.granted.folders.insert(
        FolderName("vault".to_owned()),
        "/Users/person/acme".to_owned(),
    );
    settings
        .values
        .insert(SettingKey("token".to_owned()), "hunter2".to_owned());
    settings.credentials.insert("acme.example".to_owned());
    state
        .plugins
        .settings
        .insert(PluginIdentifier("notes".to_owned()), settings);
    state
}

#[test]
fn the_diagnostic_says_the_build_the_mac_and_the_state_of_each_piece() {
    assert_eq!(
        diagnostic(&state(), &context()),
        [
            "Blossom 0.1.0",
            "Commit: 072a809bf13f",
            "macOS: 26.3.0",
            "Mac: Mac15,6",
            "",
            "Adapters:",
            "- own: own, stopped: command not found",
            "- claude: not found, off",
            "- unknown: not found, off",
            "",
            "Plugins:",
            "- notes: failed: unreadable, on",
        ]
        .join("\n")
    );
}

#[test]
fn the_diagnostic_never_carries_a_path_a_name_a_setting_or_a_host_of_the_user() {
    let text = diagnostic(&state(), &context());
    for personal in ["person", "acme", "Acme", "secret", "hunter2", "vault", "/"] {
        assert!(!text.contains(personal), "{personal} is in {text}");
    }
}

#[test]
fn a_fact_of_the_mac_keeps_only_plain_characters_and_a_bounded_length() {
    let text = diagnostic(
        &NotchState::default(),
        &DiagnosticContext {
            model: format!("Mac/Users/person\n{}", "x".repeat(200)),
            commit: String::new(),
            ..context()
        },
    );
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[1], "Commit: unknown");
    assert!(!lines[3].contains('/'));
    assert!(lines[3].len() <= "Mac: ".len() + 64);
    assert_eq!(text.lines().filter(|line| *line == "- none").count(), 2);
}
