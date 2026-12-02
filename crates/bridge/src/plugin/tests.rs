use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use blossom_application::plugin::{
    self, Capability, CommandIdentifier, FolderName, PluginIdentifier, SettingKey,
};
use blossom_application::{intent, signal};
use blossom_domain::address::WebAddress;
use blossom_domain::session::{self, Progress};

use super::capability::PluginCapability;
use super::failure::PluginFailure;
use super::folder::refusal::PluginFolderRefusal;
use super::panel::block::PluginBlock;
use super::panel::content::PluginPanelContent;
use super::status::PluginStatus;
use super::{Plugin, PluginIntent, PluginPanel};
use crate::core::Core;
use crate::credential::CredentialKeeper;
use crate::intent::Intent;
use crate::mode::{Mode, Panel};
use crate::observer::StateObserver;
use crate::signal::Signal;
use crate::snapshot::Snapshot;
use crate::stage::StageStatus;

const PATIENCE: Duration = Duration::from_secs(60);
const WASM_TARGET: &str = "wasm32-unknown-unknown";
const TALLY_PACKAGE: &str = "blossom-tally";
const PROBE_PACKAGE: &str = "blossom-probe";
const KEYED_PACKAGE: &str = "blossom-keyed";

#[test]
fn an_intent_about_a_plugin_names_it_for_the_core() {
    let named = |name: &str| PluginIdentifier(name.to_owned());
    let intents = [
        (
            PluginIntent::Enable {
                plugin_identifier: "tally".to_owned(),
            },
            plugin::PluginIntent::Enable(named("tally")),
        ),
        (
            PluginIntent::Disable {
                plugin_identifier: "tally".to_owned(),
            },
            plugin::PluginIntent::Disable(named("tally")),
        ),
        (
            PluginIntent::Install {
                path: "/downloads/tally.wasm".to_owned(),
            },
            plugin::PluginIntent::Install(PathBuf::from("/downloads/tally.wasm")),
        ),
        (
            PluginIntent::Remove {
                plugin_identifier: "tally".to_owned(),
            },
            plugin::PluginIntent::Remove(named("tally")),
        ),
        (
            PluginIntent::ChooseFolder {
                plugin_identifier: "branch".to_owned(),
                folder: "repository".to_owned(),
                path: "/Users/someone/code/blossom".to_owned(),
            },
            plugin::PluginIntent::ChooseFolder {
                plugin: named("branch"),
                folder: FolderName("repository".to_owned()),
                path: PathBuf::from("/Users/someone/code/blossom"),
            },
        ),
        (
            PluginIntent::ForgetFolder {
                plugin_identifier: "branch".to_owned(),
                folder: "repository".to_owned(),
            },
            plugin::PluginIntent::ForgetFolder {
                plugin: named("branch"),
                folder: FolderName("repository".to_owned()),
            },
        ),
        (
            PluginIntent::ChangeSetting {
                plugin_identifier: "releases".to_owned(),
                key: "repositories".to_owned(),
                value: "openai/codex".to_owned(),
            },
            plugin::PluginIntent::ChangeSetting {
                plugin: named("releases"),
                key: SettingKey("repositories".to_owned()),
                value: "openai/codex".to_owned(),
            },
        ),
        (
            PluginIntent::RunCommand {
                plugin_identifier: "tally".to_owned(),
                command_identifier: "add".to_owned(),
            },
            plugin::PluginIntent::RunCommand {
                plugin: named("tally"),
                command: CommandIdentifier("add".to_owned()),
            },
        ),
        (
            PluginIntent::OpenPanel {
                plugin_identifier: "tally".to_owned(),
            },
            plugin::PluginIntent::OpenPanel(named("tally")),
        ),
        (PluginIntent::ClosePanel, plugin::PluginIntent::ClosePanel),
        (
            PluginIntent::Grant {
                plugin_identifier: "tally".to_owned(),
                capability: PluginCapability::Network,
            },
            plugin::PluginIntent::Grant {
                plugin: named("tally"),
                capability: Capability::Network,
            },
        ),
        (
            PluginIntent::Revoke {
                plugin_identifier: "tally".to_owned(),
                capability: PluginCapability::Files,
            },
            plugin::PluginIntent::Revoke {
                plugin: named("tally"),
                capability: Capability::Files,
            },
        ),
    ];

    for (intent, expected) in intents {
        assert_eq!(
            intent::Intent::from(Intent::ManagePlugin { intent }),
            intent::Intent::ManagePlugin(expected)
        );
    }
}

#[test]
fn a_row_carries_its_state_a_meter_its_fraction_and_a_link_its_address() {
    let rows = PluginBlock::from(plugin::Block::Rows(vec![plugin::Row {
        title: "Build".to_owned(),
        subtitle: None,
        value: Some("42s".to_owned()),
        status: Some(session::StageStatus::Failed),
    }]));
    let meters = PluginBlock::from(plugin::Block::Meters(vec![
        plugin::Meter {
            label: "Requests".to_owned(),
            value: Some("3 of 4".to_owned()),
            progress: Progress::new(3, 4),
        },
        plugin::Meter {
            label: "Copying".to_owned(),
            value: None,
            progress: None,
        },
    ]));
    let links = PluginBlock::from(plugin::Block::Links(vec![plugin::Link {
        label: "Open the run".to_owned(),
        address: WebAddress::parse("https://example.com/runs/1").unwrap(),
    }]));

    let PluginBlock::Rows { rows } = rows else {
        panic!("rows did not stay rows");
    };
    assert!(matches!(rows[0].status, Some(StageStatus::Failed)));
    let PluginBlock::Meters { meters } = meters else {
        panic!("meters did not stay meters");
    };
    assert_eq!(
        meters
            .iter()
            .map(|meter| (meter.label.as_str(), meter.fraction))
            .collect::<Vec<_>>(),
        [("Requests", Some(0.75)), ("Copying", None)]
    );
    let PluginBlock::Links { links } = links else {
        panic!("links did not stay links");
    };
    assert_eq!(links[0].address, "https://example.com/runs/1");
    assert_eq!(links[0].label, "Open the run");
}

#[test]
fn the_app_reports_that_the_indicators_aged_with_the_round_it_timed() {
    assert_eq!(
        signal::Signal::from(Signal::PluginIndicatorsAged { round: 7 }),
        signal::Signal::IndicatorsAged { round: 7 }
    );
}

#[test]
fn a_plugin_that_is_on_runs_its_commands_and_shows_its_panel_through_the_core() {
    let temporary = TemporaryFolder::new("calls");
    let plugins = temporary.0.join("plugins");
    let configuration = temporary.0.join("configuration.json");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("tally.wasm"), tally()).unwrap();
    fs::write(
        &configuration,
        r#"{ "plugins": { "tally": { "enabled": true } } }"#,
    )
    .unwrap();
    let core = Core::start(
        configuration.display().to_string(),
        temporary.0.display().to_string(),
    )
    .unwrap();
    let snapshots = Snapshots::of(&core);
    snapshots.until(|snapshot| {
        named(snapshot, "tally").is_some_and(|plugin| {
            plugin.is_enabled && matches!(plugin.status, PluginStatus::Loaded { .. })
        })
    });

    for _ in 0..2 {
        core.send(run("add"));
    }
    core.send(manage(PluginIntent::OpenPanel {
        plugin_identifier: "tally".to_owned(),
    }));
    let opened = snapshots.until(|snapshot| counted(snapshot).is_some());
    assert_eq!(counted(&opened).as_deref(), Some("2"));
    let shown = plugin_panel(&opened).unwrap();
    assert_eq!(shown.plugin_identifier, "tally");
    assert_eq!(shown.tile.display_name, "Tally");
    assert!(!shown.has_opened_by_itself);

    core.send(run("reset"));
    snapshots.until(|snapshot| counted(snapshot).as_deref() == Some("0"));

    core.send(run("add"));
    let refreshed = snapshots.until(|snapshot| counted(snapshot).as_deref() == Some("1"));
    assert!(named(&refreshed, "tally").unwrap().unavailability.is_none());

    core.send(manage(PluginIntent::ClosePanel));
    snapshots.until(|snapshot| plugin_panel(snapshot).is_none());

    core.send(manage(PluginIntent::OpenPanel {
        plugin_identifier: "tally".to_owned(),
    }));
    snapshots.until(|snapshot| counted(snapshot).as_deref() == Some("1"));
    core.send(manage(PluginIntent::Disable {
        plugin_identifier: "tally".to_owned(),
    }));
    snapshots.until(|snapshot| plugin_panel(snapshot).is_none());
    core.send(run("add"));
    core.send(manage(PluginIntent::Enable {
        plugin_identifier: "tally".to_owned(),
    }));
    core.send(manage(PluginIntent::OpenPanel {
        plugin_identifier: "tally".to_owned(),
    }));
    snapshots.until(|snapshot| counted(snapshot).as_deref() == Some("0"));
}

#[test]
fn what_a_plugin_asks_for_is_listed_and_granted_or_revoked_through_the_core() {
    let temporary = TemporaryFolder::new("grants");
    let plugins = temporary.0.join("plugins");
    let configuration = temporary.0.join("configuration.json");
    fs::create_dir(&plugins).unwrap();
    fs::write(
        plugins.join("probe.wasm"),
        built(PROBE_PACKAGE, "blossom_probe.wasm"),
    )
    .unwrap();
    fs::write(plugins.join("tally.wasm"), tally()).unwrap();
    fs::write(
        plugins.join("keyed.wasm"),
        built(KEYED_PACKAGE, "blossom_keyed.wasm"),
    )
    .unwrap();
    let core = Core::start(
        configuration.display().to_string(),
        temporary.0.display().to_string(),
    )
    .unwrap();
    let snapshots = Snapshots::of(&core);

    let listed = snapshots.until(|snapshot| {
        snapshot.plugins.len() == 3
            && snapshot
                .plugins
                .iter()
                .all(|plugin| matches!(plugin.status, PluginStatus::Loaded { .. }))
    });
    let probe = named(&listed, "probe").unwrap();
    assert_eq!(probe.permissions[0].sends, ["api.example.com".to_owned()]);
    assert!(probe.permissions[0].granted_sends.is_empty());
    assert!(probe.permissions[1].sends.is_empty());
    assert!(named(&listed, "tally").unwrap().permissions.is_empty());
    assert_eq!(
        permissions(&listed),
        [
            (
                true,
                vec!["127.0.0.1".to_owned(), "api.example.com".to_owned()],
                Vec::new()
            ),
            (false, vec!["~/granted".to_owned()], Vec::new()),
        ]
    );

    core.send(manage(PluginIntent::Grant {
        plugin_identifier: "probe".to_owned(),
        capability: PluginCapability::Network,
    }));
    let granted = snapshots.until(|snapshot| !permissions(snapshot)[0].2.is_empty());
    assert_eq!(
        permissions(&granted),
        [
            (
                true,
                vec!["127.0.0.1".to_owned(), "api.example.com".to_owned()],
                vec!["127.0.0.1".to_owned(), "api.example.com".to_owned()]
            ),
            (false, vec!["~/granted".to_owned()], Vec::new()),
        ]
    );
    assert!(stored(&configuration).contains("127.0.0.1"));
    assert!(!stored(&configuration).contains("~/granted"));
    assert!(!named(&granted, "probe").unwrap().is_enabled);

    core.send(manage(PluginIntent::Revoke {
        plugin_identifier: "probe".to_owned(),
        capability: PluginCapability::Network,
    }));
    snapshots.until(|snapshot| permissions(snapshot)[0].2.is_empty());
    assert!(!stored(&configuration).contains("127.0.0.1"));

    let keeper = Arc::new(KeptInMemory::default());
    core.keep_credentials_in(Arc::clone(&keeper) as Arc<_>);
    assert!(named(&listed, "probe").unwrap().credentials.is_empty());
    let declared = &named(&listed, "keyed").unwrap().credentials;
    assert_eq!(declared.len(), 1);
    assert_eq!(declared[0].host, "api.example.com");
    assert!(!declared[0].is_kept);
    core.keep_credential(
        "keyed".to_owned(),
        "api.example.com".to_owned(),
        "s3cret-token".to_owned(),
    );
    let kept = snapshots.until(|snapshot| named(snapshot, "keyed").unwrap().credentials[0].is_kept);
    assert!(kept.plugin_unkept_credential.is_none());
    assert_eq!(
        *keeper.secrets.lock().unwrap(),
        BTreeMap::from([(
            "keyed api.example.com".to_owned(),
            "s3cret-token".to_owned()
        )])
    );
    assert!(stored(&configuration).contains("\"credentials\""));
    assert!(!stored(&configuration).contains("s3cret-token"));
    core.keep_credential(
        "keyed".to_owned(),
        "elsewhere.example.com".to_owned(),
        "s3cret-elsewhere".to_owned(),
    );
    let unkept = snapshots.until(|snapshot| snapshot.plugin_unkept_credential.is_some());
    assert_eq!(
        unkept.plugin_unkept_credential.as_ref().unwrap().host,
        "elsewhere.example.com"
    );
    core.send(manage(PluginIntent::ForgetCredential {
        plugin_identifier: "keyed".to_owned(),
        host: "api.example.com".to_owned(),
    }));
    snapshots.until(|snapshot| !named(snapshot, "keyed").unwrap().credentials[0].is_kept);
    assert!(keeper.secrets.lock().unwrap().is_empty());

    let folders = &named(&listed, "probe").unwrap().folders;
    assert_eq!(
        folders
            .iter()
            .map(|folder| (
                folder.name.as_str(),
                folder.title.as_str(),
                folder.chosen.clone()
            ))
            .collect::<Vec<_>>(),
        [("work", "Work", None)]
    );
    core.send(manage(PluginIntent::ChooseFolder {
        plugin_identifier: "probe".to_owned(),
        folder: "work".to_owned(),
        path: temporary.0.display().to_string(),
    }));
    let refused = snapshots.until(|snapshot| snapshot.plugin_refused_folder.is_some());
    let refused_folder = refused.plugin_refused_folder.as_ref().unwrap();
    assert_eq!(
        (
            refused_folder.plugin_identifier.as_str(),
            refused_folder.folder.as_str()
        ),
        ("probe", "work")
    );
    assert!(matches!(
        refused_folder.refusal,
        PluginFolderRefusal::OutsideHome | PluginFolderRefusal::NotAFolder
    ));
    assert_eq!(named(&refused, "probe").unwrap().folders[0].chosen, None);

    let settings = &named(&refused, "probe").unwrap().settings;
    assert_eq!(
        settings
            .iter()
            .map(|setting| (
                setting.key.as_str(),
                setting.default_value.as_str(),
                setting.value.clone()
            ))
            .collect::<Vec<_>>(),
        [("place", "Lisbon", None)]
    );
    core.send(manage(PluginIntent::ChangeSetting {
        plugin_identifier: "probe".to_owned(),
        key: "place".to_owned(),
        value: "Por\u{202e}to".to_owned(),
    }));
    let refused_setting = snapshots.until(|snapshot| snapshot.plugin_refused_setting.is_some());
    assert_eq!(
        refused_setting.plugin_refused_setting.as_ref().unwrap().key,
        "place"
    );
    core.send(manage(PluginIntent::ChangeSetting {
        plugin_identifier: "probe".to_owned(),
        key: "place".to_owned(),
        value: "Porto".to_owned(),
    }));
    let changed = snapshots.until(|snapshot| {
        named(snapshot, "probe").unwrap().settings[0]
            .value
            .as_deref()
            == Some("Porto")
    });
    assert!(changed.plugin_refused_setting.is_none());
    assert!(stored(&configuration).contains("Porto"));
    assert!(!stored(&configuration).contains("folders\": [{"));
}

#[test]
fn a_plugin_in_the_folder_is_managed_through_the_core_without_a_restart() {
    let temporary = TemporaryFolder::new("managing");
    let plugins = temporary.0.join("plugins");
    let configuration = temporary.0.join("configuration.json");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("tally.wasm"), tally()).unwrap();
    fs::write(plugins.join("broken.wasm"), "not web assembly").unwrap();
    let second = temporary.0.join("Second Tally.wasm");
    fs::write(&second, tally()).unwrap();
    let notes = temporary.0.join("notes.txt");
    fs::write(&notes, "not a plugin").unwrap();

    let core = Core::start(
        configuration.display().to_string(),
        temporary.0.display().to_string(),
    )
    .unwrap();
    let snapshots = Snapshots::of(&core);

    let loaded = snapshots.until(|snapshot| {
        snapshot.plugins.len() == 2
            && snapshot
                .plugins
                .iter()
                .all(|plugin| !matches!(plugin.status, PluginStatus::Loading))
    });
    let [broken, tally] = loaded.plugins.as_slice() else {
        panic!("the core listed {} plugins", loaded.plugins.len());
    };
    assert_eq!(broken.identifier, "broken");
    assert!(matches!(
        broken.status,
        PluginStatus::Failed {
            failure: PluginFailure::Unreadable { .. }
        }
    ));
    assert_eq!(tally.identifier, "tally");
    assert!(!tally.is_enabled);
    let PluginStatus::Loaded { description } = &tally.status else {
        panic!("the sample plugin did not load");
    };
    assert_eq!(description.tile.display_name, "Tally");
    assert_eq!(description.tile.initials, "T");
    assert!(description.tile.logo.is_some());
    assert!(description.contributions.has_indicator);
    assert!(description.contributions.has_panel);
    assert_eq!(
        description
            .contributions
            .commands
            .iter()
            .map(|command| (command.identifier.as_str(), command.title.as_str()))
            .collect::<Vec<_>>(),
        [("add", "Add one"), ("reset", "Start again")]
    );

    core.send(manage(PluginIntent::Enable {
        plugin_identifier: "tally".to_owned(),
    }));
    snapshots.until(|snapshot| is_enabled(snapshot, "tally"));
    assert!(stored(&configuration).contains(r#""enabled": true"#));

    core.send(manage(PluginIntent::Disable {
        plugin_identifier: "tally".to_owned(),
    }));
    snapshots.until(|snapshot| !is_enabled(snapshot, "tally"));
    assert!(!stored(&configuration).contains(r#""enabled": true"#));

    core.send(manage(PluginIntent::Install {
        path: second.display().to_string(),
    }));
    snapshots.until(|snapshot| is_enabled(snapshot, "second-tally"));
    assert!(plugins.join("second-tally.wasm").exists());

    core.send(manage(PluginIntent::Install {
        path: notes.display().to_string(),
    }));
    let rejected = snapshots.until(|snapshot| snapshot.plugin_rejection.is_some());
    assert_eq!(rejected.plugin_rejection.unwrap().file_name, "notes.txt");
    assert!(!plugins.join("notes.wasm").exists());

    core.send(manage(PluginIntent::Remove {
        plugin_identifier: "tally".to_owned(),
    }));
    let removed = snapshots.until(|snapshot| named(snapshot, "tally").is_none());
    assert_eq!(removed.plugins.len(), 2);
    assert!(!plugins.join("tally.wasm").exists());
    assert!(plugins.join("broken.wasm").exists());
    assert!(stored(&configuration).contains("second-tally"));
    assert!(!stored(&configuration).contains(r#""tally""#));
}

struct TemporaryFolder(PathBuf);

impl TemporaryFolder {
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("blossom-bridge-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Snapshots(Receiver<Snapshot>);

impl Snapshots {
    fn of(core: &Core) -> Self {
        let (sender, receiver) = mpsc::channel();
        core.subscribe(Arc::new(Forwarder(sender)));
        Self(receiver)
    }

    fn until(&self, is_expected: impl Fn(&Snapshot) -> bool) -> Snapshot {
        loop {
            let snapshot = self
                .0
                .recv_timeout(PATIENCE)
                .expect("the core never delivered the expected snapshot");
            if is_expected(&snapshot) {
                return snapshot;
            }
        }
    }
}

#[derive(Default)]
struct KeptInMemory {
    secrets: Mutex<BTreeMap<String, String>>,
}

impl CredentialKeeper for KeptInMemory {
    fn read(&self, account: String) -> Option<String> {
        self.secrets.lock().unwrap().get(&account).cloned()
    }

    fn write(&self, account: String, secret: String) -> bool {
        self.secrets.lock().unwrap().insert(account, secret);
        true
    }

    fn delete(&self, account: String) {
        self.secrets.lock().unwrap().remove(&account);
    }
}

struct Forwarder(Sender<Snapshot>);

impl StateObserver for Forwarder {
    fn state_changed(&self, snapshot: Snapshot) {
        let _ = self.0.send(snapshot);
    }
}

fn manage(intent: PluginIntent) -> Intent {
    Intent::ManagePlugin { intent }
}

fn run(command_identifier: &str) -> Intent {
    manage(PluginIntent::RunCommand {
        plugin_identifier: "tally".to_owned(),
        command_identifier: command_identifier.to_owned(),
    })
}

fn counted(snapshot: &Snapshot) -> Option<String> {
    let PluginPanelContent::Shown { panel } = &plugin_panel(snapshot)?.content else {
        return None;
    };
    panel.blocks.iter().find_map(|block| match block {
        PluginBlock::Rows { rows } => rows.first()?.value.clone(),
        _ => None,
    })
}

fn plugin_panel(snapshot: &Snapshot) -> Option<&PluginPanel> {
    let Mode::Panel {
        panel: Panel::Plugin { panel },
    } = &snapshot.mode
    else {
        return None;
    };
    Some(panel)
}

fn permissions(snapshot: &Snapshot) -> Vec<(bool, Vec<String>, Vec<String>)> {
    named(snapshot, "probe")
        .unwrap()
        .permissions
        .iter()
        .map(|permission| {
            (
                matches!(permission.capability, PluginCapability::Network),
                permission.asked.clone(),
                permission.granted.clone(),
            )
        })
        .collect()
}

fn named<'snapshot>(snapshot: &'snapshot Snapshot, identifier: &str) -> Option<&'snapshot Plugin> {
    snapshot
        .plugins
        .iter()
        .find(|plugin| plugin.identifier == identifier)
}

fn is_enabled(snapshot: &Snapshot, identifier: &str) -> bool {
    named(snapshot, identifier).is_some_and(|plugin| plugin.is_enabled)
}

fn stored(configuration: &Path) -> String {
    fs::read_to_string(configuration).unwrap()
}

fn tally() -> Vec<u8> {
    built(TALLY_PACKAGE, "blossom_tally.wasm")
}

fn built(package: &str, module: &str) -> Vec<u8> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| workspace.join("target"), PathBuf::from);
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "build",
            "--package",
            package,
            "--target",
            WASM_TARGET,
            "--release",
        ])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&workspace)
        .status()
        .unwrap();
    assert!(status.success(), "{package} did not build");

    fs::read(target.join(WASM_TARGET).join("release").join(module)).unwrap()
}
