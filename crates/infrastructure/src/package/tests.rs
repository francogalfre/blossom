use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use blossom_application::catalog::CatalogHook;
use blossom_application::event::Event;
use blossom_application::package::{
    PackageFile, PackageIdentifier, PackageListing, PackageOrigin, PackageReport, PackageTask,
    PackageTrust, PackageVersion, ResolvedPackage,
};
use blossom_application::ports::{AdapterPackages, PackageInstaller};

use super::fixture::{Built, built, placed};
use super::{FolderPackages, PackageFolders};
use crate::temporary::TemporaryFolder;

const SETTINGS: (&str, &str, &str) = ("settings", ".claude/settings.json", "{\"hooks\":{}}");
const NEWER_SETTINGS: (&str, &str, &str) = (
    "settings",
    ".claude/settings.json",
    "{\"hooks\":{\"Stop\":[]}}",
);

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let home = Self {
            folder: TemporaryFolder::new(&format!("packages-{name}")),
        };
        let runtime = home.application().join("Contents/Helpers/bun");
        fs::create_dir_all(runtime.parent().unwrap()).unwrap();
        fs::write(runtime, b"").unwrap();
        home
    }

    fn application(&self) -> std::path::PathBuf {
        self.folder.0.join("Blossom.app")
    }

    fn included(&self) -> std::path::PathBuf {
        self.application().join("Contents/Resources/adapters")
    }

    fn support(&self) -> std::path::PathBuf {
        self.folder.0.join("support")
    }

    fn packages(&self) -> FolderPackages {
        FolderPackages::new(&self.application(), &self.support())
    }

    fn resolve(&self, identifier: &PackageIdentifier) -> Option<ResolvedPackage> {
        let folders = PackageFolders::new(&self.application(), &self.support());
        let candidates = folders.candidates(identifier);
        trusting(&candidates).chosen(candidates)
    }
}

fn trusting(candidates: &[ResolvedPackage]) -> PackageTrust {
    PackageTrust {
        installed: candidates
            .iter()
            .map(|package| package.digest.clone())
            .collect(),
        revoked: Vec::new(),
    }
}

fn chosen(listing: &PackageListing, identifier: &PackageIdentifier) -> Option<ResolvedPackage> {
    let candidates: Vec<ResolvedPackage> = listing
        .packages
        .iter()
        .filter(|package| &package.identifier == identifier)
        .cloned()
        .collect();
    trusting(&candidates).chosen(candidates)
}

fn claude() -> PackageIdentifier {
    PackageIdentifier("claude".to_owned())
}

fn version(text: &str) -> PackageVersion {
    PackageVersion::parsed(text).unwrap()
}

fn reports(packages: &FolderPackages, tasks: Vec<PackageTask>) -> Vec<PackageReport> {
    let (sender, receiver) = mpsc::channel();
    packages.start(std::sync::Arc::new(move |events: Vec<Event>| {
        for event in events {
            if let Event::PackageReported(report) = event {
                let _ = sender.send(report);
            }
        }
    }));
    let mut reports = vec![receiver.recv_timeout(Duration::from_secs(5)).unwrap()];
    for task in tasks {
        let answers = !matches!(task, PackageTask::Keep(_));
        packages.perform(task);
        if answers {
            reports.push(receiver.recv_timeout(Duration::from_secs(5)).unwrap());
        }
    }
    reports
}

fn install(built: &Built) -> PackageTask {
    PackageTask::Install {
        adapter: Box::new(built.adapter.clone()),
        files: built.files.clone().into(),
    }
}

fn installed(report: &PackageReport) -> Result<&PackageListing, &String> {
    match report {
        PackageReport::Installed { outcome, .. } => outcome.as_ref(),
        report => panic!("{report:?}"),
    }
}

fn files_under(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            found.push(path.display().to_string());
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                found.extend(files_under(&path));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn an_update_is_installed_whole_beside_the_included_one_and_tried_before_it_is_kept() {
    let home = Home::new("update");
    placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
    let packages = home.packages();
    let update = built("claude", "0.2.0", &[NEWER_SETTINGS]);

    let seen = reports(&packages, vec![install(&update)]);

    let listing = installed(&seen[1]).unwrap();
    let trial = listing.trial(&claude()).unwrap();
    assert_eq!(trial.version, version("0.2.0"));
    assert_eq!(trial.previous, Some(version("0.1.0")));
    assert!(trial.has_other_hooks);
    let resolved = home.resolve(&claude()).unwrap();
    assert_eq!(resolved.origin, PackageOrigin::Catalog);
    assert_eq!(resolved.digest, update.adapter.digest);
    assert!(home.support().join("previous/claude").is_dir());

    packages.perform(PackageTask::Keep(claude()));
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while home.support().join("previous/claude").exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!home.support().join("previous/claude").exists());
    assert_eq!(home.resolve(&claude()).unwrap().version, version("0.2.0"));
}

#[test]
fn an_update_that_does_not_start_goes_back_to_the_version_before() {
    let home = Home::new("restore");
    placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
    placed(
        &home.support().join("adapters"),
        &built("claude", "0.2.0", &[SETTINGS]),
    );
    let packages = home.packages();

    let seen = reports(
        &packages,
        vec![
            install(&built("claude", "0.3.0", &[SETTINGS])),
            PackageTask::Restore {
                identifier: claude(),
                revoked: Vec::new(),
            },
        ],
    );

    let trial = installed(&seen[1])
        .unwrap()
        .trial(&claude())
        .unwrap()
        .clone();
    assert_eq!(trial.previous, Some(version("0.2.0")));
    assert!(!trial.has_other_hooks);
    let PackageReport::Restored { listing, .. } = &seen[2] else {
        panic!("{:?}", seen[2]);
    };
    assert_eq!(listing.trials, []);
    assert_eq!(
        chosen(listing, &claude()).unwrap().version,
        version("0.2.0")
    );
    assert!(!home.support().join("previous/claude").exists());

    let home = Home::new("restore-included");
    placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
    let packages = home.packages();
    let seen = reports(
        &packages,
        vec![
            install(&built("claude", "0.2.0", &[SETTINGS])),
            PackageTask::Restore {
                identifier: claude(),
                revoked: Vec::new(),
            },
        ],
    );
    let PackageReport::Restored { listing, .. } = &seen[2] else {
        panic!("{:?}", seen[2]);
    };
    let restored = chosen(listing, &claude()).unwrap();
    assert_eq!(
        (restored.version, restored.origin),
        (version("0.1.0"), PackageOrigin::Included)
    );
    assert!(!home.support().join("adapters/claude").exists());
}

#[test]
fn a_package_that_is_not_its_entry_is_refused_and_leaves_nothing_behind() {
    let changes: [fn(&mut Built); 5] = [
        |built| {
            let extra = built.files.len();
            built.files.push(PackageFile {
                path: "hooks/keys.json".to_owned(),
                content: b"{}".to_vec(),
            });
            assert!(built.files.len() > extra);
        },
        |built| built.adapter.tool.program = "codex".to_owned(),
        |built| {
            built.adapter.hooks.push(CatalogHook {
                target: ".ssh/config".into(),
                digest: "0".repeat(64),
            })
        },
        |built| built.files[1].content = b"fetch('https://elsewhere')".to_vec(),
        |built| built.adapter.identifier = PackageIdentifier("codex".to_owned()),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let home = Home::new(&format!("refused-{index}"));
        let packages = home.packages();
        let mut hostile = built("claude", "0.1.0", &[SETTINGS]);
        change(&mut hostile);

        let seen = reports(&packages, vec![install(&hostile)]);

        assert!(installed(&seen[1]).is_err(), "{index}");
        assert_eq!(home.resolve(&claude()), None, "{index}");
        assert!(
            files_under(&home.support().join("adapters")).is_empty()
                && files_under(&home.support().join("staging")).is_empty()
                && files_under(&home.support().join("previous")).is_empty(),
            "{index}: {:?}",
            files_under(&home.support())
        );
    }
}

#[test]
fn a_package_never_writes_outside_its_folder() {
    let hostile_paths = [
        "../escaped.json",
        "hooks/../../escaped.json",
        "/tmp/escaped.json",
        "hooks/sub/escaped.json",
        "hooks/.json",
        "manifest.json/../../escaped.json",
    ];
    for (index, path) in hostile_paths.into_iter().enumerate() {
        let home = Home::new(&format!("outside-{index}"));
        let packages = home.packages();
        let mut hostile = built("claude", "0.1.0", &[]);
        hostile.files.push(PackageFile {
            path: path.to_owned(),
            content: b"{}".to_vec(),
        });

        let seen = reports(&packages, vec![install(&hostile)]);

        assert!(installed(&seen[1]).is_err(), "{path}");
        assert!(!home.folder.0.join("escaped.json").exists(), "{path}");
        assert!(!home.support().join("escaped.json").exists(), "{path}");
    }

    let home = Home::new("outside-link");
    let outside = home.folder.0.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(home.support().join("staging")).unwrap();
    symlink(&outside, home.support().join("staging/claude")).unwrap();
    let packages = home.packages();
    let seen = reports(
        &packages,
        vec![install(&built("claude", "0.1.0", &[SETTINGS]))],
    );
    assert!(installed(&seen[1]).is_ok());
    assert!(files_under(&outside).is_empty());

    let home = Home::new("outside-giant");
    let packages = home.packages();
    let mut giant = built("claude", "0.1.0", &[]);
    giant.files[1].content = vec![b' '; 4 * 1024 * 1024 + 1];
    let seen = reports(&packages, vec![install(&giant)]);
    assert!(installed(&seen[1]).is_err());
    assert!(files_under(&home.support().join("adapters")).is_empty());
}

#[test]
fn a_version_that_is_not_newer_than_the_one_that_runs_is_never_installed() {
    for (included, offered) in [("0.2.0", "0.2.0"), ("0.3.0", "0.2.0")] {
        let home = Home::new(&format!("older-{included}-{offered}"));
        placed(&home.included(), &built("claude", included, &[SETTINGS]));
        let packages = home.packages();

        let seen = reports(
            &packages,
            vec![install(&built("claude", offered, &[SETTINGS]))],
        );

        assert!(installed(&seen[1]).is_err());
        assert_eq!(
            home.resolve(&claude()).unwrap().origin,
            PackageOrigin::Included
        );
    }
}

#[test]
fn an_interrupted_installation_is_never_read_and_is_undone_at_the_next_start() {
    let home = Home::new("interrupted");
    placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
    let half = home.support().join("staging/claude");
    fs::create_dir_all(&half).unwrap();
    fs::write(half.join("main.js"), b"half").unwrap();
    placed(
        &home.support().join("previous"),
        &built("claude", "0.2.0", &[SETTINGS]),
    );
    let packages = home.packages();

    let seen = reports(&packages, Vec::new());

    let PackageReport::Listed(listing) = &seen[0] else {
        panic!("{:?}", seen[0]);
    };
    assert_eq!(listing.trials, []);
    assert!(!home.support().join("staging").exists());
    assert!(!home.support().join("previous/claude").exists());
    let restored = home.resolve(&claude()).unwrap();
    assert_eq!(
        (restored.version, restored.origin),
        (version("0.2.0"), PackageOrigin::Catalog)
    );
}

#[test]
fn an_update_left_untried_by_a_quit_is_tried_again_at_the_next_start() {
    let home = Home::new("untried");
    placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
    placed(
        &home.support().join("adapters"),
        &built("claude", "0.2.0", &[SETTINGS]),
    );
    fs::create_dir_all(home.support().join("previous/claude")).unwrap();

    let seen = reports(&home.packages(), Vec::new());

    let PackageReport::Listed(listing) = &seen[0] else {
        panic!("{:?}", seen[0]);
    };
    let trial = listing.trial(&claude()).unwrap();
    assert_eq!(
        (trial.version, trial.previous),
        (version("0.2.0"), Some(version("0.1.0")))
    );
}

#[test]
fn a_package_whose_files_are_not_its_manifest_resolves_to_nothing() {
    let changes: [fn(&Path); 4] = [
        |folder| fs::write(folder.join("main.js"), b"changed").unwrap(),
        |folder| {
            fs::remove_file(folder.join("main.js")).unwrap();
            symlink("/etc/hosts", folder.join("main.js")).unwrap();
        },
        |folder| {
            let real = folder.with_file_name("real");
            fs::rename(folder, &real).unwrap();
            symlink(&real, folder).unwrap();
        },
        |folder| fs::rename(folder, folder.with_file_name("codex")).unwrap(),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let home = Home::new(&format!("reader-{index}"));
        placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
        change(&home.included().join("claude"));

        assert_eq!(home.resolve(&claude()), None, "{index}");
        assert_eq!(
            home.resolve(&PackageIdentifier("codex".to_owned())),
            None,
            "{index}"
        );
    }
}

#[test]
fn a_hostile_identifier_names_no_folder() {
    let home = Home::new("hostile");
    let packages = home.packages();
    for name in ["../claude", "claude/../../x", "", "Claude"] {
        let mut hostile = built("claude", "0.1.0", &[]);
        hostile.adapter.identifier = PackageIdentifier(name.to_owned());

        let seen = reports(&packages, vec![install(&hostile)]);

        assert!(installed(&seen[1]).is_err(), "{name:?}");
        assert_eq!(home.resolve(&PackageIdentifier(name.to_owned())), None);
    }
    assert!(files_under(&home.support()).is_empty() || !home.support().join("adapters").exists());
}

#[test]
fn a_revoked_version_before_is_never_brought_back() {
    let home = Home::new("restore-revoked");
    placed(&home.included(), &built("claude", "0.1.0", &[SETTINGS]));
    let withdrawn = built("claude", "0.2.0", &[SETTINGS]);
    placed(&home.support().join("adapters"), &withdrawn);
    let packages = home.packages();

    let seen = reports(
        &packages,
        vec![
            install(&built("claude", "0.3.0", &[SETTINGS])),
            PackageTask::Restore {
                identifier: claude(),
                revoked: vec![withdrawn.adapter.digest.clone()],
            },
        ],
    );

    let PackageReport::Restored { listing, .. } = &seen[2] else {
        panic!("{:?}", seen[2]);
    };
    let restored = chosen(listing, &claude()).unwrap();
    assert_eq!(
        (restored.version, restored.origin),
        (version("0.1.0"), PackageOrigin::Included)
    );
    assert!(!home.support().join("previous/claude").exists());
    assert!(!home.support().join("adapters/claude").exists());
}

#[test]
fn a_trust_moved_into_the_state_keeps_its_package_and_trusts_none_written_by_hand() {
    let home = Home::new("moved-trust");
    super::fixture::write_package(
        &home.included().join("claude"),
        "claude",
        "0.1.0",
        b"included\n",
    );
    let catalog = home.support().join("adapters");
    super::fixture::write_package(&catalog.join("claude"), "claude", "0.2.0", b"signed\n");
    super::fixture::write_package(&catalog.join("codex"), "codex", "0.2.0", b"by hand\n");
    let folders = PackageFolders::new(&home.application(), &home.support());
    let trusted = folders
        .candidates(&PackageIdentifier("claude".to_owned()))
        .into_iter()
        .find(|package| package.origin == PackageOrigin::Catalog)
        .unwrap();
    let configuration = home.support().join("configuration.json");
    fs::write(
        &configuration,
        format!(
            r#"{{ "catalog": {{ "sequence": 3, "digest": "", "revoked": [], "installed": ["{}"] }} }}"#,
            trusted.digest
        ),
    )
    .unwrap();
    let store = crate::storage::FileConfigurationStore::new(configuration.clone());

    for _ in 0..2 {
        let record = blossom_application::ports::ConfigurationStore::load(&store)
            .unwrap()
            .catalog;
        let trust = PackageTrust {
            installed: record.installed,
            revoked: Vec::new(),
        };

        assert_eq!(
            folders
                .resolve(&PackageIdentifier("claude".to_owned()), &trust)
                .map(|package| (package.origin, package.digest)),
            Some((PackageOrigin::Catalog, trusted.digest.clone()))
        );
        assert_eq!(
            folders.resolve(&PackageIdentifier("codex".to_owned()), &trust),
            None
        );
    }
    assert!(
        !fs::read_to_string(&configuration)
            .unwrap()
            .contains("installed")
    );
    assert!(
        fs::read_to_string(home.support().join("state.json"))
            .unwrap()
            .contains(&trusted.digest)
    );
}
