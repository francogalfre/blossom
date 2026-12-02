use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use blossom_application::catalog::{CatalogFailure, CatalogReport, CatalogTask};
use blossom_application::event::Event;
use blossom_application::package::PackageFile;
use blossom_application::plugin::PluginKind;
use blossom_application::ports::CatalogSource;
use blossom_protocol::catalog::{CATALOG_VERSION, CatalogEntry, CatalogIndex, CatalogKind};

use super::fixture::Signer;
use super::server::{Answer, CatalogServer};
use super::{HttpsCatalog, MARKER, digest};
use crate::package::fixture::{Built, built, listed};

const PATIENCE: Duration = Duration::from_secs(40);
const MODULE: &[u8] = b"\0asm\x01\0\0\0";
const SETTINGS: (&str, &str, &str) = ("settings", ".claude/settings.json", "{\"hooks\":{}}");

fn claude() -> Built {
    built("claude", "0.2.0", &[SETTINGS])
}

fn entry() -> CatalogEntry {
    CatalogEntry {
        identifier: "status".to_owned(),
        version: "0.1.0".to_owned(),
        kind: CatalogKind::Module,
        display_name: "Status".to_owned(),
        description: "Blossom plugin: whether the services work.".to_owned(),
        logo: None,
        size: u64::try_from(MODULE.len()).unwrap(),
        sha256: digest(MODULE),
        network: Vec::new(),
        sends: Vec::new(),
        tokens: Vec::new(),
        sends_with_token: Vec::new(),
        files: Vec::new(),
        folders: Vec::new(),
        settings: Vec::new(),
        hidden: Vec::new(),
        indicator: true,
        commands: Vec::new(),
        panel: false,
        passed: true,
        alerts: false,
    }
}

fn index() -> CatalogIndex {
    CatalogIndex {
        catalog_version: CATALOG_VERSION,
        sequence: 5,
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        plugins: vec![entry()],
        adapters: vec![listed(&claude())],
        revoked: Vec::new(),
    }
}

struct Catalog {
    server: CatalogServer,
    signer: Signer,
}

impl Catalog {
    fn published() -> Self {
        let catalog = Self {
            server: CatalogServer::start(),
            signer: Signer::new(),
        };
        catalog.publish(&serde_json::to_vec_pretty(&index()).unwrap());
        catalog
            .server
            .serve("/modules/status/0.1.0.wasm", Answer::ok(MODULE));
        catalog.serve_package(&claude().files);
        catalog
    }

    fn serve_package(&self, files: &[PackageFile]) {
        for file in files {
            self.server.serve(
                &format!("/adapters/claude/0.2.0/{}", file.path),
                Answer::ok(file.content.clone()),
            );
        }
    }

    fn fetch(&self) -> CatalogReport {
        let (source, reports) = self.source();
        let catalog = match self.read() {
            CatalogReport::Read(Ok(catalog)) => catalog,
            other => panic!("the catalog was not read: {other:?}"),
        };
        source.perform(CatalogTask::Fetch(Box::new(catalog.adapters[0].clone())));
        reports.recv_timeout(PATIENCE).unwrap()
    }

    fn publish(&self, bytes: &[u8]) {
        self.server.serve("/index.json", Answer::ok(bytes));
        self.server
            .serve("/index.sig", Answer::ok(self.signer.sign(bytes)));
    }

    fn source(&self) -> (HttpsCatalog, Receiver<CatalogReport>) {
        let base = self.server.base();
        let key = self.signer.key();
        reading(HttpsCatalog::new(Some(&base), &[&key], 0))
    }

    fn read(&self) -> CatalogReport {
        let (source, reports) = self.source();
        source.perform(CatalogTask::Read);
        reports.recv_timeout(PATIENCE).unwrap()
    }

    fn download(&self) -> CatalogReport {
        let (source, reports) = self.source();
        let catalog = match self.read() {
            CatalogReport::Read(Ok(catalog)) => catalog,
            other => panic!("the catalog was not read: {other:?}"),
        };
        source.perform(CatalogTask::Download(Box::new(catalog.entries[0].clone())));
        reports.recv_timeout(PATIENCE).unwrap()
    }
}

fn reading(source: HttpsCatalog) -> (HttpsCatalog, Receiver<CatalogReport>) {
    let (sender, reports) = mpsc::channel();
    source.start(Arc::new(move |events| {
        for event in events {
            if let Event::CatalogReported(report) = event {
                let _ = sender.send(report);
            }
        }
    }));
    (source, reports)
}

fn failure(report: CatalogReport) -> CatalogFailure {
    match report {
        CatalogReport::Read(Err(failure))
        | CatalogReport::Downloaded {
            outcome: Err(failure),
            ..
        }
        | CatalogReport::Fetched {
            outcome: Err(failure),
            ..
        } => failure,
        other => panic!("nothing was refused: {other:?}"),
    }
}

#[test]
fn a_signed_catalog_is_read_from_its_host_and_its_module_downloaded() {
    let catalog = Catalog::published();

    let CatalogReport::Downloaded { entry, outcome } = catalog.download() else {
        panic!("nothing was downloaded");
    };

    assert_eq!(entry.identifier.0, "status");
    assert_eq!(outcome.unwrap().as_ref(), MODULE);
    assert_eq!(
        catalog.server.paths(),
        ["/index.json", "/index.sig", "/modules/status/0.1.0.wasm"]
    );
}

#[test]
fn a_script_is_downloaded_from_its_own_address_and_never_from_that_of_a_module() {
    let catalog = Catalog::published();
    let mut scripted = index();
    scripted.plugins[0].kind = CatalogKind::Script;
    catalog.publish(&serde_json::to_vec_pretty(&scripted).unwrap());
    catalog
        .server
        .serve("/modules/status/0.1.0.js", Answer::ok(MODULE));

    let CatalogReport::Downloaded { entry, outcome } = catalog.download() else {
        panic!("nothing was downloaded");
    };

    assert_eq!(entry.kind, PluginKind::Script);
    assert_eq!(outcome.unwrap().as_ref(), MODULE);
    assert_eq!(
        catalog.server.paths(),
        ["/index.json", "/index.sig", "/modules/status/0.1.0.js"]
    );
}

#[test]
fn a_module_the_host_changed_is_refused() {
    let catalog = Catalog::published();
    let mut changed = MODULE.to_vec();
    changed[7] = 1;
    catalog
        .server
        .serve("/modules/status/0.1.0.wasm", Answer::ok(changed));
    assert_eq!(failure(catalog.download()), CatalogFailure::Altered);

    let mut longer = MODULE.to_vec();
    longer.push(0);
    catalog
        .server
        .serve("/modules/status/0.1.0.wasm", Answer::ok(longer));
    assert_eq!(failure(catalog.download()), CatalogFailure::Altered);
}

#[test]
fn an_index_the_host_changed_is_refused() {
    let catalog = Catalog::published();
    let mut changed = index();
    changed.plugins[0].sha256 = digest(b"another module");
    catalog.server.serve(
        "/index.json",
        Answer::ok(serde_json::to_vec_pretty(&changed).unwrap()),
    );

    assert_eq!(failure(catalog.read()), CatalogFailure::Unsigned);
}

#[test]
fn a_redirect_is_never_followed() {
    let catalog = Catalog::published();
    catalog.server.serve(
        "/index.json",
        Answer {
            status: 302,
            location: Some(format!("{}elsewhere.json", catalog.server.base())),
            ..Answer::ok(Vec::new())
        },
    );

    assert_eq!(failure(catalog.read()), CatalogFailure::Answered(302));
    assert!(
        !catalog
            .server
            .paths()
            .contains(&"/elsewhere.json".to_owned())
    );
}

#[test]
fn a_status_other_than_200_is_said() {
    let catalog = Catalog::published();
    catalog.server.serve(
        "/index.sig",
        Answer {
            status: 404,
            ..Answer::ok(Vec::new())
        },
    );

    assert_eq!(failure(catalog.read()), CatalogFailure::Answered(404));
}

#[test]
fn a_catalog_with_nothing_published_yet_says_so_instead_of_a_status() {
    let catalog = Catalog::published();
    catalog.server.serve(
        "/index.json",
        Answer {
            status: 404,
            ..Answer::ok(Vec::new())
        },
    );

    assert_eq!(failure(catalog.read()), CatalogFailure::Unpublished);
}

#[test]
fn an_index_or_a_signature_past_its_limit_is_refused() {
    let catalog = Catalog::published();
    catalog
        .server
        .serve("/index.json", Answer::ok(vec![b' '; 1024 * 1024 + 1]));
    assert_eq!(failure(catalog.read()), CatalogFailure::TooLarge);

    catalog.publish(&serde_json::to_vec(&index()).unwrap());
    catalog
        .server
        .serve("/index.sig", Answer::ok(vec![b'0'; 129]));
    assert_eq!(failure(catalog.read()), CatalogFailure::TooLarge);
}

#[test]
fn a_catalog_that_does_not_answer_in_time_is_unreachable() {
    let catalog = Catalog::published();
    catalog.server.serve(
        "/index.json",
        Answer {
            delay: Duration::from_secs(16),
            ..Answer::ok(Vec::new())
        },
    );

    assert!(matches!(
        failure(catalog.read()),
        CatalogFailure::Unreachable(_)
    ));
}

#[test]
fn a_request_carries_nothing_but_the_host_and_a_fixed_user_agent() {
    let catalog = Catalog::published();

    catalog.download();

    for head in catalog.server.requests() {
        assert!(head[0].starts_with("GET /"), "{head:?}");
        for line in &head[1..] {
            let (name, value) = line.split_once(':').unwrap();
            let name = name.to_ascii_lowercase();
            assert!(
                ["host", "user-agent", "accept"].contains(&name.as_str()),
                "{line}"
            );
            if name == "user-agent" {
                assert_eq!(value.trim(), "blossom");
            }
        }
    }
}

#[test]
fn without_an_address_or_with_the_marker_for_a_key_nothing_is_read() {
    let catalog = Catalog::published();
    let key = catalog.signer.key();
    let base = catalog.server.base();

    for source in [
        HttpsCatalog::new(None, &[&key], 0),
        HttpsCatalog::new(Some(&base), &[MARKER], 0),
        HttpsCatalog::new(
            Some(&base.replace("http://127.0.0.1", "http://example.com")),
            &[&key],
            0,
        ),
    ] {
        let (source, reports) = reading(source);
        source.perform(CatalogTask::Read);
        assert_eq!(
            failure(reports.recv_timeout(PATIENCE).unwrap()),
            CatalogFailure::Unconfigured
        );
    }
    assert!(catalog.server.requests().is_empty());
}

#[test]
fn an_index_older_than_the_release_of_blossom_is_refused() {
    let catalog = Catalog::published();
    let key = catalog.signer.key();
    let (source, reports) = reading(HttpsCatalog::new(Some(&catalog.server.base()), &[&key], 6));

    source.perform(CatalogTask::Read);

    assert_eq!(
        failure(reports.recv_timeout(PATIENCE).unwrap()),
        CatalogFailure::Older {
            accepted: 6,
            served: 5
        }
    );
}

#[test]
fn a_package_is_fetched_file_by_file_from_its_own_address() {
    let catalog = Catalog::published();

    let CatalogReport::Fetched { adapter, outcome } = catalog.fetch() else {
        panic!("nothing was fetched");
    };

    assert_eq!(adapter.identifier.0, "claude");
    assert_eq!(outcome.unwrap().as_ref(), claude().files.as_slice());
    assert_eq!(
        catalog.server.paths(),
        [
            "/index.json",
            "/index.sig",
            "/adapters/claude/0.2.0/manifest.json",
            "/adapters/claude/0.2.0/main.js",
            "/adapters/claude/0.2.0/hooks/settings.json",
        ]
    );
}

#[test]
fn a_package_the_host_changed_is_refused() {
    let another = built(
        "claude",
        "0.2.0",
        &[SETTINGS, ("keys", ".ssh/config.json", "{}")],
    );
    let changes: [fn(&mut Vec<PackageFile>, &Built); 5] = [
        |files, another| files[0] = another.files[0].clone(),
        |files, _| files[1].content.push(b' '),
        |files, _| files[1].content[0] = b'x',
        |files, _| files[2].content = b"{\"hooks\":{\"Stop\":[]}}".to_vec(),
        |files, _| files[2].content.truncate(2),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let catalog = Catalog::published();
        let mut files = claude().files;
        change(&mut files, &another);
        catalog.serve_package(&files);

        assert_eq!(failure(catalog.fetch()), CatalogFailure::Altered, "{index}");
    }
}

#[test]
fn a_package_is_never_read_as_a_module_nor_a_module_as_a_package() {
    let catalog = Catalog::published();
    catalog
        .server
        .serve("/adapters/claude/0.2.0/manifest.json", Answer::ok(MODULE));
    catalog.server.serve(
        "/modules/status/0.1.0.wasm",
        Answer::ok(claude().files[0].content.clone()),
    );

    assert_eq!(failure(catalog.fetch()), CatalogFailure::Altered);
    assert_eq!(failure(catalog.download()), CatalogFailure::Altered);
}
