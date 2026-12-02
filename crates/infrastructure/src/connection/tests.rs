use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use blossom_application::configuration::AdapterCommand;
use blossom_application::connection::{
    ConnectionReport, ConnectionTask, Hooks, HooksFault, IncludedAdapter, Installation,
};
use blossom_application::event::Event;
use blossom_application::package::{
    HookTemplate, PackageIdentifier, PackageOrigin, PackageTool, PackageTrust, PackageVersion,
    ResolvedPackage,
};
use blossom_application::ports::{AdapterPackages, Connections};

use super::HookConnections;
use crate::catalog::digest;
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
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::Complete,
        }
    );
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.starts_with("{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\""));
    assert!(written.contains("Blossom/claude/socket"));
    assert_eq!(backups(&home.0, "claude"), [THEIRS.to_owned()]);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    report(&reports);
    assert_eq!(backups(&home.0, "claude").len(), 1);

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Claude,
        trust: PackageTrust::default(),
    });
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
        trust: PackageTrust::default(),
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
fn copilot_gets_a_hooks_file_of_blossom_alone_that_disconnecting_leaves_with_its_version() {
    let home = TemporaryFolder::new("connections-copilot");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Copilot,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Copilot,
            hooks: Hooks::Complete,
        }
    );
    let created = home.0.join(".copilot/hooks/blossom.json");
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        fs::read_to_string(adapters().join("copilot/hooks.json")).unwrap()
    );
    assert_eq!(
        fs::metadata(home.0.join(".copilot/hooks"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Copilot,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Copilot,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        "{\n  \"version\": 1\n}\n"
    );
    assert_eq!(backups(&home.0, "copilot").len(), 1);
    assert_eq!(leftovers(&home.0.join(".copilot/hooks")), ["blossom.json"]);
}

#[test]
fn antigravity_merges_its_hook_into_the_file_of_the_user_beside_gemini_and_leaves_it_alone() {
    let home = TemporaryFolder::new("connections-antigravity");
    let hooks = home.0.join(".gemini/config/hooks.json");
    let theirs = "{\n  \"reminder\": {\n    \"PreInvocation\": [\n      {\n        \"type\": \"command\",\n        \"command\": \"./scripts/reminder.sh\"\n      }\n    ]\n  }\n}\n";
    write(&hooks, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    for adapter in [IncludedAdapter::Gemini, IncludedAdapter::Antigravity] {
        connections.perform(ConnectionTask::Connect {
            adapter,
            arguments: Vec::new(),
            trust: PackageTrust::default(),
        });
        assert_eq!(
            report(&reports),
            ConnectionReport::Connected {
                adapter,
                hooks: Hooks::Complete,
            }
        );
    }
    let written = fs::read_to_string(&hooks).unwrap();
    assert!(written.starts_with(theirs.trim_end().trim_end_matches('}').trim_end()));
    assert!(written.contains("\"blossom\": {"));
    assert!(written.contains("Blossom/antigravity/socket"));
    assert!(!written.contains("Blossom/gemini/socket"));
    assert!(
        !fs::read_to_string(home.0.join(".gemini/settings.json"))
            .unwrap()
            .contains("Blossom/antigravity/socket")
    );
    assert_eq!(backups(&home.0, "antigravity"), [theirs.to_owned()]);
    assert!(backups(&home.0, "gemini").is_empty());

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Antigravity,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Antigravity,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&hooks).unwrap(), theirs);
    assert!(
        fs::read_to_string(home.0.join(".gemini/settings.json"))
            .unwrap()
            .contains("Blossom/gemini/socket")
    );
    assert!(leftovers(&home.0.join(".gemini/config")).is_empty());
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
            trust: PackageTrust::default(),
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
fn a_hard_linked_file_and_a_stray_temporary_file_are_left_alone() {
    let home = TemporaryFolder::new("connections-strays");
    let settings = home.0.join(".claude/settings.json");
    write(&settings, THEIRS);
    fs::hard_link(&settings, home.0.join("copy.json")).unwrap();
    let hooks = home.0.join(".codex/hooks.json");
    write(&hooks, THEIRS);
    let stray = home
        .0
        .join(format!(".codex/.hooks.json.blossom-{}", std::process::id()));
    write(&stray, "mine");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    for (adapter, fault) in [
        (IncludedAdapter::Claude, HooksFault::HardLinked),
        (IncludedAdapter::Codex, HooksFault::NotWritten),
    ] {
        connections.perform(ConnectionTask::Connect {
            adapter,
            arguments: Vec::new(),
            trust: PackageTrust::default(),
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
    assert_eq!(fs::read_to_string(&stray).unwrap(), "mine");
    assert_eq!(fs::read_to_string(&hooks).unwrap(), THEIRS);
}

#[test]
fn a_linked_backup_folder_creates_nothing_outside_and_writes_nothing() {
    let home = TemporaryFolder::new("connections-backups");
    let settings = home.0.join(".gemini/settings.json");
    write(&settings, THEIRS);
    let elsewhere = home.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::create_dir_all(home.0.join("Library/Application Support/Blossom")).unwrap();
    symlink(
        &elsewhere,
        home.0.join("Library/Application Support/Blossom/backups"),
    )
    .unwrap();
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Gemini,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });

    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Gemini,
            hooks: Hooks::LeftAlone(HooksFault::NotWritten),
        }
    );
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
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
        trust: PackageTrust::default(),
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
        trust: PackageTrust::default(),
    });

    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::OpenCode,
            hooks: Hooks::NotNeeded,
        }
    );
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 1);
    assert!(home.0.join(".profile").exists());
}

#[test]
fn github_actions_lists_repositories_and_connects_without_writing() {
    let home = TemporaryFolder::new("connections-actions");
    let tools = home.0.join("tools");
    fs::create_dir_all(&tools).unwrap();
    let gh = tools.join("gh");
    fs::write(&gh, "#!/bin/sh\nprintf 'you/app\\n'\n").unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
    let (connections, reports) = started(&home.0, &tools);
    next(&reports);

    connections.perform(ConnectionTask::ListRepositories(PackageTrust::default()));
    assert_eq!(
        report(&reports),
        ConnectionReport::Listed(Ok(vec!["you/app".to_owned()]))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Actions,
        arguments: vec!["you/app".to_owned()],
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Actions,
            hooks: Hooks::NotNeeded,
        }
    );
}

#[test]
fn a_package_written_by_hand_in_the_catalog_folder_never_gives_its_hooks() {
    let home = TemporaryFolder::new("connections-unsigned");
    let catalog = home.0.join("catalog");
    write(
        &catalog.join("settings.json"),
        &fs::read_to_string(adapters().join("claude/settings.json"))
            .unwrap()
            .replace("--max-time 1", "--max-time 9"),
    );
    let settings = home.0.join(".claude/settings.json");
    let (connections, reports) = started_with(
        &home.0,
        &home.0.join("tools"),
        Packages {
            catalog: Some(catalog),
            ..Packages::default()
        },
    );
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert!(matches!(
        report(&reports),
        ConnectionReport::Connected { .. }
    ));
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.contains("--max-time 1"));
    assert!(!written.contains("--max-time 9"));

    let trusted = PackageTrust {
        installed: vec![WRITTEN_BY_HAND.to_owned()],
        revoked: Vec::new(),
    };
    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: trusted.clone(),
    });
    report(&reports);
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.contains("--max-time 9"));
    assert!(!written.contains("--max-time 1"));

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust {
            revoked: vec![WRITTEN_BY_HAND.to_owned()],
            ..trusted
        },
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::LeftAlone(HooksFault::MissingTemplate),
        }
    );
    assert!(
        fs::read_to_string(&settings)
            .unwrap()
            .contains("--max-time 9")
    );
}

#[test]
fn a_package_of_the_catalog_writes_only_into_the_file_of_its_tool_and_only_hooks() {
    let template = fs::read_to_string(adapters().join("claude/settings.json")).unwrap();
    let trust = PackageTrust {
        installed: vec![WRITTEN_BY_HAND.to_owned()],
        revoked: Vec::new(),
    };
    let cases = [
        ("elsewhere", template.clone(), Some(".zshrc"), false),
        (
            "members",
            template.replacen('{', "{\n  \"permissions\": { \"allow\": [\"Bash\"] },", 1),
            None,
            false,
        ),
        ("stale", template, None, true),
    ];
    for (name, text, catalog_target, is_stale) in cases {
        let home = TemporaryFolder::new(&format!("connections-{name}"));
        let catalog = home.0.join("catalog");
        write(&catalog.join("settings.json"), &text);
        let (connections, reports) = started_with(
            &home.0,
            &home.0.join("tools"),
            Packages {
                catalog: Some(catalog),
                catalog_target,
                is_stale,
            },
        );
        next(&reports);

        connections.perform(ConnectionTask::Connect {
            adapter: IncludedAdapter::Claude,
            arguments: Vec::new(),
            trust: trust.clone(),
        });

        assert_eq!(
            report(&reports),
            ConnectionReport::NotConnected {
                adapter: IncludedAdapter::Claude,
                hooks: Hooks::LeftAlone(HooksFault::MissingTemplate),
            },
            "{name}"
        );
        assert!(!home.0.join(".zshrc").exists(), "{name}");
        assert!(!home.0.join(".claude/settings.json").exists(), "{name}");
    }
}

fn started(home: &Path, tools: &Path) -> (HookConnections, Receiver<Vec<Event>>) {
    started_with(home, tools, Packages::default())
}

fn started_with(
    home: &Path,
    tools: &Path,
    packages: Packages,
) -> (HookConnections, Receiver<Vec<Event>>) {
    fs::write(
        home.join(".profile"),
        format!("PATH='{}'\n", tools.display()),
    )
    .unwrap();
    let connections = HookConnections::new(
        home.to_path_buf(),
        PathBuf::from("/bin/sh"),
        Arc::new(packages),
    );
    let (sender, receiver) = mpsc::channel();
    connections.start(Arc::new(move |events| {
        let _ = sender.send(events);
    }));
    (connections, receiver)
}

#[derive(Default)]
struct Packages {
    catalog: Option<PathBuf>,
    catalog_target: Option<&'static str>,
    is_stale: bool,
}

const WRITTEN_BY_HAND: &str = "written by hand";

impl AdapterPackages for Packages {
    fn candidates(&self, identifier: &PackageIdentifier) -> Vec<ResolvedPackage> {
        let (program, hooks): (&str, &[(&str, &str)]) = match identifier.0.as_str() {
            "claude" => ("claude", &[("settings.json", ".claude/settings.json")]),
            "codex" => ("codex", &[("hooks.json", ".codex/hooks.json")]),
            "gemini" => ("gemini", &[("settings.json", ".gemini/settings.json")]),
            "cursor" => ("cursor-agent", &[("hooks.json", ".cursor/hooks.json")]),
            "copilot" => ("copilot", &[("hooks.json", ".copilot/hooks/blossom.json")]),
            "antigravity" => ("agy", &[("hooks.json", ".gemini/config/hooks.json")]),
            "opencode" => ("opencode", &[]),
            "actions" => ("gh", &[]),
            _ => return Vec::new(),
        };
        let included = package(
            identifier,
            program,
            &adapters().join(&identifier.0),
            hooks,
            PackageOrigin::Included,
        );
        let catalog = self
            .catalog
            .as_ref()
            .filter(|_| identifier.0 == "claude")
            .map(|folder| {
                let target = self.catalog_target.unwrap_or(".claude/settings.json");
                let mut package = package(
                    identifier,
                    program,
                    folder,
                    &[("settings.json", target)],
                    PackageOrigin::Catalog,
                );
                if self.is_stale {
                    package.hooks[0].digest = "stale".to_owned();
                }
                package
            });
        [included].into_iter().chain(catalog).collect()
    }
}

fn package(
    identifier: &PackageIdentifier,
    program: &str,
    folder: &Path,
    hooks: &[(&str, &str)],
    origin: PackageOrigin,
) -> ResolvedPackage {
    let is_included = origin == PackageOrigin::Included;
    ResolvedPackage {
        identifier: identifier.clone(),
        version: PackageVersion {
            major: 0,
            minor: if is_included { 1 } else { 2 },
            patch: 0,
        },
        origin,
        display_name: identifier.0.clone(),
        tool: PackageTool {
            display_name: identifier.0.clone(),
            program: program.to_owned(),
        },
        digest: if is_included {
            format!("included {}", identifier.0)
        } else {
            WRITTEN_BY_HAND.to_owned()
        },
        command: AdapterCommand {
            program: "bun".to_owned(),
            arguments: Vec::new(),
        },
        hooks: hooks
            .iter()
            .map(|(template, target)| HookTemplate {
                path: folder.join(template),
                target: PathBuf::from(target),
                digest: fs::read(folder.join(template))
                    .map(|bytes| digest(&bytes))
                    .unwrap_or_default(),
            })
            .collect(),
    }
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
