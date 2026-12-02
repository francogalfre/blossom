use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use blossom_application::connection::{
    ConnectionReport, ConnectionTask, Hooks, HooksFault, IncludedAdapter, Installation,
};
use blossom_application::event::Event;
use blossom_application::ports::Connections;

use super::HookConnections;
use crate::package::ClonePackages;
use crate::temporary::TemporaryFolder;

const PATIENCE: Duration = Duration::from_secs(10);
const THEIRS: &str = "{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";

#[test]
fn what_is_installed_and_connected_is_found_through_the_path_of_the_login_shell() {
    let home = TemporaryFolder::new("connections-inspect");
    let tools = home.0.join("tools");
    program(&tools.join("claude"));
    program(&home.0.join(".opencode/bin/opencode"));
    write(&home.0.join(".codex/hooks.json"), "// mine\n{}");
    let (connections, reports) = started(&home.0, &tools);

    let inspected = next(&reports);

    assert_eq!(inspected.len(), IncludedAdapter::ALL.len());
    assert_eq!(
        inspection(&inspected, IncludedAdapter::Claude),
        (Installation::Found, Hooks::Absent)
    );
    assert_eq!(
        inspection(&inspected, IncludedAdapter::Codex),
        (Installation::Missing, Hooks::LeftAlone(HooksFault::NotJson))
    );
    assert_eq!(
        inspection(&inspected, IncludedAdapter::OpenCode),
        (Installation::Found, Hooks::NotNeeded)
    );
    drop(connections);
}

#[test]
fn connecting_merges_the_hooks_keeps_a_dated_copy_and_disconnecting_gives_the_file_back() {
    let home = TemporaryFolder::new("connections-connect");
    let settings = home.0.join(".claude/settings.json");
    write(&settings, THEIRS);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
    });
    let ConnectionReport::Connected { command, hooks, .. } = report(&reports) else {
        panic!("not connected");
    };
    assert_eq!(hooks, Hooks::Complete);
    assert_eq!(command.program, "bun");
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.starts_with("{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\""));
    assert!(written.contains("Blossom/claude/socket"));
    assert_eq!(backups(&home.0, "claude"), [THEIRS.to_owned()]);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
    });
    report(&reports);
    assert_eq!(backups(&home.0, "claude").len(), 1);

    connections.perform(ConnectionTask::Disconnect(IncludedAdapter::Claude));
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(backups(&home.0, "claude").len(), 2);
    assert!(leftovers(&home.0.join(".claude")).is_empty());
}

#[test]
fn a_missing_file_and_its_folder_are_created_with_the_hooks_of_blossom_alone() {
    let home = TemporaryFolder::new("connections-create");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Cursor,
        arguments: Vec::new(),
    });

    assert!(matches!(
        report(&reports),
        ConnectionReport::Connected { .. }
    ));
    let created = home.0.join(".cursor/hooks.json");
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        fs::read_to_string(adapters().join("cursor/hooks.json")).unwrap()
    );
    assert_eq!(
        fs::metadata(&created).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(backups(&home.0, "cursor").is_empty());
}

#[test]
fn a_file_blossom_cannot_or_may_not_write_is_left_as_it_was() {
    let home = TemporaryFolder::new("connections-refused");
    let settings = home.0.join(".gemini/settings.json");
    write(&settings, THEIRS);
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o444)).unwrap();
    fs::create_dir_all(home.0.join(".codex/hooks.json")).unwrap();
    fs::create_dir_all(home.0.join(".claude")).unwrap();
    symlink(
        home.0.join("nowhere.json"),
        home.0.join(".claude/settings.json"),
    )
    .unwrap();
    write(&home.0.join(".cursor/hooks.json"), "{\"version\": 1,}");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    for (adapter, fault) in [
        (IncludedAdapter::Gemini, HooksFault::ReadOnly),
        (IncludedAdapter::Codex, HooksFault::NotAFile),
        (IncludedAdapter::Claude, HooksFault::NotAFile),
        (IncludedAdapter::Cursor, HooksFault::NotJson),
    ] {
        connections.perform(ConnectionTask::Connect {
            adapter,
            arguments: Vec::new(),
        });
        assert_eq!(
            report(&reports),
            ConnectionReport::NotConnected {
                adapter,
                hooks: Hooks::LeftAlone(fault),
            }
        );
    }
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(
        fs::read_to_string(home.0.join(".cursor/hooks.json")).unwrap(),
        "{\"version\": 1,}"
    );
    assert!(!home.0.join("nowhere.json").exists());
    assert!(!home.0.join("Library").exists());
}

#[test]
fn a_linked_file_is_written_where_the_link_leads_and_the_link_stays() {
    let home = TemporaryFolder::new("connections-link");
    let real = home.0.join("dotfiles/claude.json");
    write(&real, THEIRS);
    fs::create_dir_all(home.0.join(".claude")).unwrap();
    let link = home.0.join(".claude/settings.json");
    symlink(&real, &link).unwrap();
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
    });
    report(&reports);

    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::read_to_string(&real)
            .unwrap()
            .contains("Blossom/claude/socket")
    );
}

#[test]
fn opencode_connects_without_writing_anything() {
    let home = TemporaryFolder::new("connections-opencode");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::OpenCode,
        arguments: Vec::new(),
    });

    let ConnectionReport::Connected { hooks, command, .. } = report(&reports) else {
        panic!("not connected");
    };
    assert_eq!(hooks, Hooks::NotNeeded);
    assert!(command.arguments[1].ends_with("opencode/source/main.ts"));
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 1);
    assert!(home.0.join(".profile").exists());
}

#[test]
fn the_repositories_to_watch_become_the_arguments_of_the_actions_adapter() {
    let home = TemporaryFolder::new("connections-actions");
    let tools = home.0.join("tools");
    fs::create_dir_all(&tools).unwrap();
    let gh = tools.join("gh");
    fs::write(&gh, "#!/bin/sh\nprintf 'you/app\\n'\n").unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
    let (connections, reports) = started(&home.0, &tools);
    next(&reports);

    connections.perform(ConnectionTask::ListRepositories);
    assert_eq!(
        report(&reports),
        ConnectionReport::Listed(Ok(vec!["you/app".to_owned()]))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Actions,
        arguments: vec!["you/app".to_owned()],
    });
    let ConnectionReport::Connected { command, .. } = report(&reports) else {
        panic!("not connected");
    };
    assert_eq!(
        command.arguments.last().map(String::as_str),
        Some("you/app")
    );
}

fn started(home: &Path, tools: &Path) -> (HookConnections, Receiver<Vec<Event>>) {
    fs::write(
        home.join(".profile"),
        format!("PATH='{}'\n", tools.display()),
    )
    .unwrap();
    let connections = HookConnections::new(
        home.to_path_buf(),
        PathBuf::from("/bin/sh"),
        Arc::new(ClonePackages::new(adapters())),
    );
    let (sender, receiver) = mpsc::channel();
    connections.start(Arc::new(move |events| {
        let _ = sender.send(events);
    }));
    (connections, receiver)
}

fn adapters() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../adapters")
}

fn next(reports: &Receiver<Vec<Event>>) -> Vec<Event> {
    reports.recv_timeout(PATIENCE).unwrap()
}

fn report(reports: &Receiver<Vec<Event>>) -> ConnectionReport {
    match next(reports).pop() {
        Some(Event::ConnectionReported(report)) => report,
        other => panic!("{other:?}"),
    }
}

fn inspection(events: &[Event], wanted: IncludedAdapter) -> (Installation, Hooks) {
    events
        .iter()
        .find_map(|event| match event {
            Event::ConnectionReported(ConnectionReport::Inspected {
                adapter,
                installation,
                hooks,
            }) if *adapter == wanted => Some((*installation, *hooks)),
            _ => None,
        })
        .unwrap()
}

fn backups(home: &Path, name: &str) -> Vec<String> {
    let folder = home
        .join("Library/Application Support/Blossom/backups")
        .join(name);
    let Ok(entries) = fs::read_dir(&folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
    paths.sort();
    paths
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
}

fn leftovers(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("blossom"))
        .collect()
}

fn program(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "#!/bin/sh\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
