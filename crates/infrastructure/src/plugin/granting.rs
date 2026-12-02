use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use blossom_application::plugin::{
    Access, Answer, Block, CommandIdentifier, Credential, CredentialKind, FolderName,
    FolderRefusal, Indicator, PluginFailure, PluginKind, PluginReport, PluginTask, Question,
    Secret, SettingKey, Situation, TIME_LIMIT,
};
use blossom_application::ports::{CredentialStore, PluginHost};
use blossom_protocol::plugin::{
    EntryKind, FileRequest, FolderRequest, Moment, NetworkPost, NetworkRequest, NetworkResponse,
    Refusal,
};

use super::fixture::{self, Reports, TemporaryFolder, listening, named};
use super::internet::Internet;
use super::local::LocalClock;
use super::server::Server;
use super::{Clock, CredentialMemory, ExtismPluginHost, Network, files, network, sandbox};

const LOCAL_HOST: &str = "127.0.0.1";
const SENDING_HOST: &str = "api.example.com";
const LARGE_FILE_SIZE: u64 = 1024 * 1024 + 1;
const SHORT_TIME: Duration = Duration::from_millis(300);
const ATTEMPTS_UNDER_LOAD: usize = 3;

#[test]
fn the_probe_asks_for_one_host_it_sends_to_and_one_folder() {
    let description = sandbox::describe(PluginKind::Module, fixture::probe()).unwrap();

    assert_eq!(
        description.asks,
        Access {
            hosts: scope([LOCAL_HOST, SENDING_HOST]),
            paths: scope(["~/granted"]),
            folders: Default::default(),
            settings: Default::default(),
            sends: scope([SENDING_HOST]),
            sends_with_credential: Default::default(),
            credentials: Default::default(),
        }
    );
    let keyed = sandbox::describe(PluginKind::Module, fixture::keyed()).unwrap();
    assert_eq!(keyed.asks.sends_with_credential, scope([SENDING_HOST]));
    assert_eq!(
        keyed.credentials,
        [Credential {
            host: SENDING_HOST.to_owned(),
            kind: CredentialKind::Bearer,
        }]
    );
}

#[test]
fn a_plugin_that_was_granted_nothing_reaches_nothing() {
    let server = Server::start();
    let probing = Probing::start("nothing", &server);

    let read = probing.run("read", &Access::default());
    let listed = probing.run("list", &Access::default());
    let fetched = probing.run("fetch", &Access::default());

    assert_eq!(read.len(), 8);
    assert_eq!(listed.len(), 6);
    assert_eq!(fetched.len(), 4);
    for (tried, outcome) in read.iter().chain(&listed).chain(&fetched) {
        assert_eq!(outcome, "refused: NotGranted", "{tried}");
    }
    assert_eq!(server.requests(), Vec::<String>::new());
}

#[test]
fn a_plugin_reads_the_clock_of_the_mac_in_seconds_without_a_grant() {
    let server = Server::start();
    let probing = Probing::start("clock", &server);
    let seconds_now = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .cast_signed()
    };

    let before = seconds_now();
    let told = probing.run("now", &Access::default());
    let after = seconds_now();

    let [first, second, offset] = told_time(&told["now"]);
    assert!((before..=after).contains(&first), "{told:?}");
    assert_eq!(first, second);
    assert_eq!(offset % (15 * 60), 0, "{told:?}");
    assert!(offset.abs() <= 14 * 60 * 60, "{told:?}");
    assert_eq!(server.requests(), Vec::<String>::new());
}

#[test]
fn the_time_told_stands_still_within_a_call_and_moves_between_calls() {
    let folder = TemporaryFolder::new("grant-ticking");
    let plugins = folder.path().join("plugins");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("probe.wasm"), fixture::probe()).unwrap();
    let (sink, reports) = listening();
    let host = ExtismPluginHost::reaching(
        plugins,
        None,
        Arc::new(Internet),
        Arc::new(Ticking::default()),
        Arc::new(CredentialMemory::default()),
    );
    host.start(sink);
    assert!(matches!(reports.next(), PluginReport::Found(_)));
    reports.described(1);

    let mut told = Vec::new();
    for _ in 0..2 {
        host.perform(PluginTask::Ask {
            identifier: named("probe"),
            generation: 1,
            question: command("now"),
            access: Access::default(),
            situation: Situation::default(),
        });
        let Ok(Answer::Command(Some(panel))) = reports.answer().2 else {
            panic!("the probe did not tell the time");
        };
        let [Block::Rows(rows)] = panel.blocks.as_slice() else {
            panic!("the probe did not answer with rows");
        };
        told.push(told_time(rows[0].value.as_deref().unwrap_or_default()));
    }

    assert_eq!(told[0][0], told[0][1]);
    assert_eq!(told[1][0], told[1][1]);
    assert!(told[1][0] > told[0][0], "{told:?}");
}

#[test]
fn a_plugin_reads_the_folder_it_was_granted_and_nothing_outside_it() {
    let server = Server::start();
    let probing = Probing::start("files", &server);
    let access = Access {
        hosts: BTreeSet::new(),
        paths: scope(["~/granted"]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    };

    let read = probing.run("read", &access);
    let listed = probing.run("list", &access);
    let fetched = probing.run("fetch", &access);

    assert_eq!(
        read["~/granted/endpoint.txt"],
        format!("ok: {}", server.url("/"))
    );
    for outside in [
        "~/secret.txt",
        "~/granted/../secret.txt",
        "~/granted/link.txt",
        "/etc/hosts",
        "granted/endpoint.txt",
    ] {
        assert_eq!(read[outside], "refused: NotAllowed", "{outside}");
    }
    assert_eq!(read["~/granted/large.txt"], "refused: TooLarge");
    assert_eq!(read["~/granted"], "refused: Failed");
    assert_eq!(
        listed["~/granted"],
        "ok: binary:File endpoint.txt:File large.txt:File link.txt:Other linked:Other nested:Folder"
    );
    assert_eq!(listed["~/granted/nested"], "ok: deep.txt:File");
    for outside in ["~/granted/../", "~/granted/linked", "~/"] {
        assert_eq!(listed[outside], "refused: NotAllowed", "{outside}");
    }
    assert_eq!(listed["~/granted/endpoint.txt"], "refused: Failed");
    for (tried, outcome) in &fetched {
        assert_eq!(outcome, "refused: NotGranted", "{tried}");
    }
    assert_eq!(server.requests(), Vec::<String>::new());
}

#[test]
fn a_plugin_reaches_the_host_it_was_granted_and_no_other() {
    let server = Server::start();
    let probing = Probing::start("network", &server);
    let access = Access {
        hosts: scope([LOCAL_HOST]),
        paths: scope(["~/granted"]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    };

    let fetched = probing.run("fetch", &access);

    assert_eq!(fetched["granted"], "ok: 200 sunny");
    for other in ["elsewhere", "insecure", "disguised"] {
        assert_eq!(fetched[other], "refused: NotAllowed", "{other}");
    }
    assert_eq!(server.requests(), ["GET / HTTP/1.1"]);
}

#[test]
fn a_plugin_reads_its_settings_without_a_grant_and_a_change_reaches_the_next_call() {
    let server = Server::start();
    let probing = Probing::start("settings", &server);
    let with = |value: &str| Access {
        settings: BTreeMap::from([(SettingKey("place".to_owned()), value.to_owned())]),
        ..Access::default()
    };

    assert_eq!(
        probing.run("settings", &with("Lisbon"))["settings"],
        "ok: place=Lisbon"
    );
    assert_eq!(
        probing.run("settings", &with("Porto"))["settings"],
        "ok: place=Porto"
    );
    assert_eq!(
        probing.run("settings", &Access::default())["settings"],
        "ok:"
    );
    assert_eq!(server.requests(), Vec::<String>::new());
}

#[test]
fn a_plugin_posts_only_to_a_host_it_declares_it_sends_to_and_only_json_within_its_size() {
    let folder = TemporaryFolder::new("grant-posting");
    let home = furnished(folder.path(), "http://127.0.0.1:9/");
    let plugins = folder.path().join("plugins");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("probe.wasm"), fixture::probe()).unwrap();
    let recorded = Arc::new(Recorded::default());
    let (sink, reports) = listening();
    let host = ExtismPluginHost::reaching(
        plugins,
        Some(home),
        Arc::clone(&recorded) as Arc<dyn Network>,
        Arc::new(LocalClock),
        Arc::new(CredentialMemory::default()),
    );
    host.start(sink);
    assert!(matches!(reports.next(), PluginReport::Found(_)));
    reports.described(1);
    let run = |access: &Access| {
        host.perform(PluginTask::Ask {
            identifier: named("probe"),
            generation: 1,
            question: command("post"),
            access: access.clone(),
            situation: Situation::default(),
        });
        let Ok(Answer::Command(Some(panel))) = reports.answer().2 else {
            panic!("the probe did not answer with a panel");
        };
        let [Block::Rows(rows)] = panel.blocks.as_slice() else {
            panic!("the probe did not answer with rows");
        };
        rows.iter()
            .map(|row| (row.title.clone(), row.value.clone().unwrap_or_default()))
            .collect::<BTreeMap<_, _>>()
    };
    let reading_only = Access {
        hosts: scope([LOCAL_HOST, SENDING_HOST]),
        ..Access::default()
    };
    let sending = Access {
        sends: scope([SENDING_HOST]),
        ..reading_only.clone()
    };

    for (tried, outcome) in run(&reading_only) {
        assert_eq!(outcome, "refused: NotAllowed", "{tried}");
    }
    assert_eq!(*recorded.asked.lock().unwrap(), Vec::<String>::new());

    let posted = run(&sending);
    assert_eq!(posted["posted"], "ok: 200 small");
    assert_eq!(posted["plain"], "refused: NotAllowed");
    assert_eq!(posted["typed"], "refused: NotAllowed");
    assert_eq!(posted["broken"], "refused: NotAllowed");
    assert_eq!(posted["large"], "refused: TooLarge");
    assert_eq!(
        *recorded.asked.lock().unwrap(),
        [r#"POST https://api.example.com/graphql {"query":"{ viewer { name } }"}"#]
    );
}

#[test]
fn a_credential_kept_for_a_host_reaches_it_only_as_granted_and_never_the_plugin() {
    let folder = TemporaryFolder::new("grant-credential");
    let home = furnished(folder.path(), "http://127.0.0.1:9/");
    let plugins = folder.path().join("plugins");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("keyed.wasm"), fixture::keyed()).unwrap();
    let recorded = Arc::new(Recorded::default());
    let credentials = Arc::new(CredentialMemory::default());
    credentials.write(
        &named("keyed"),
        SENDING_HOST,
        &Secret::new("s3cret".to_owned()).unwrap(),
    );
    let (sink, reports) = listening();
    let host = ExtismPluginHost::reaching(
        plugins,
        Some(home),
        Arc::clone(&recorded) as Arc<dyn Network>,
        Arc::new(LocalClock),
        credentials,
    );
    host.start(sink);
    assert!(matches!(reports.next(), PluginReport::Found(_)));
    reports.described(1);
    let run = |access: &Access| {
        recorded.asked.lock().unwrap().clear();
        host.perform(PluginTask::Ask {
            identifier: named("keyed"),
            generation: 1,
            question: command("credential"),
            access: access.clone(),
            situation: Situation::default(),
        });
        let Ok(Answer::Command(Some(panel))) = reports.answer().2 else {
            panic!("the probe did not answer with a panel");
        };
        let [Block::Rows(rows)] = panel.blocks.as_slice() else {
            panic!("the probe did not answer with rows");
        };
        let rows: BTreeMap<String, String> = rows
            .iter()
            .map(|row| (row.title.clone(), row.value.clone().unwrap_or_default()))
            .collect();
        (rows, recorded.asked.lock().unwrap().clone())
    };
    let without = Access {
        hosts: scope([SENDING_HOST]),
        sends: scope([SENDING_HOST]),
        ..Access::default()
    };
    let reading = Access {
        credentials: BTreeMap::from([(SENDING_HOST.to_owned(), CredentialKind::Bearer)]),
        ..without.clone()
    };
    let posting = Access {
        sends_with_credential: scope([SENDING_HOST]),
        ..reading.clone()
    };
    let query = r#"{"query":"{ viewer { name } }"}"#;

    let (answered, asked) = run(&without);
    assert_eq!(
        asked,
        [
            "https://api.example.com/whoami".to_owned(),
            format!("POST https://api.example.com/graphql {query}"),
        ]
    );
    assert_eq!(answered["forged"], "refused: NotAllowed");
    assert_eq!(answered["echoed"], "refused: NotAllowed");

    let (answered, asked) = run(&reading);
    assert_eq!(
        asked,
        [
            "https://api.example.com/whoami authorization=Bearer s3cret".to_owned(),
            format!("POST https://api.example.com/graphql {query}"),
        ]
    );
    assert_eq!(answered["read"], "ok: 200 small");
    assert_eq!(answered["forged"], "refused: NotAllowed");

    let (answered, asked) = run(&posting);
    assert_eq!(
        asked,
        [
            "https://api.example.com/whoami authorization=Bearer s3cret".to_owned(),
            format!("POST https://api.example.com/graphql {query} authorization=Bearer s3cret"),
        ]
    );
    assert!(answered.values().all(|value| !value.contains("s3cret")));
}

#[test]
fn the_internet_posts_the_body_and_its_type_and_follows_no_redirect() {
    let server = Server::start();
    let mut posting = request(&server.url("/graphql"));
    posting.post = Some(NetworkPost {
        content_type: "application/json".to_owned(),
        body: r#"{"query":"{ viewer { name } }"}"#.to_owned(),
    });

    let answered = Internet
        .fetch(&posting, true, Duration::from_secs(5))
        .unwrap();
    assert_eq!(answered.body, r#"{"data":{"viewer":{"name":"someone"}}}"#);
    posting.url = server.url("/redirect");
    let redirected = Internet
        .fetch(&posting, true, Duration::from_secs(5))
        .unwrap();
    assert_eq!(redirected.status, 302);
    assert_eq!(
        server.requests(),
        [
            r#"POST /graphql HTTP/1.1 {"query":"{ viewer { name } }"}"#,
            r#"POST /redirect HTTP/1.1 {"query":"{ viewer { name } }"}"#
        ]
    );
}

#[test]
fn a_plugin_reads_back_only_the_headers_it_names_and_only_plain_ones() {
    let server = Server::start();
    let probing = Probing::start("headers", &server);
    let access = Access {
        hosts: scope([LOCAL_HOST]),
        paths: scope(["~/granted"]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    };

    let answered = probing.run("headers", &access);

    assert_eq!(
        answered["asked"],
        "ok: x-ratelimit-remaining=42 x-twice=first"
    );
    assert_eq!(answered["cookie"], "refused: NotAllowed");
    assert_eq!(answered["capital"], "refused: NotAllowed");
    assert_eq!(answered["seventeen"], "refused: NotAllowed");
    assert_eq!(server.requests(), ["GET /headers HTTP/1.1"]);
}

#[test]
fn a_plugin_reads_a_large_file_many_times_in_one_call_without_running_out_of_memory() {
    let server = Server::start();
    let probing = Probing::start("reread", &server);
    fs::write(
        probing.folder.path().join("home/granted/bulky.txt"),
        "x".repeat(1024 * 1024),
    )
    .unwrap();
    let access = Access {
        hosts: BTreeSet::new(),
        paths: scope(["~/granted"]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    };

    let answered =
        (0..ATTEMPTS_UNDER_LOAD).find_map(|_| match probing.ask(command("reread"), &access) {
            Ok(Answer::Command(Some(panel))) => Some(panel),
            _ => None,
        });

    let Some(panel) = answered else {
        panic!("the probe ran out on every attempt");
    };
    let [Block::Rows(rows)] = panel.blocks.as_slice() else {
        panic!("the probe did not answer with rows");
    };
    assert_eq!(rows[0].value.as_deref(), Some("ok: read 20 times"));
}

#[test]
fn a_revoked_grant_is_gone_on_the_next_call() {
    let server = Server::start();
    let probing = Probing::start("revoked", &server);
    let granted = Access {
        hosts: scope([LOCAL_HOST]),
        paths: scope(["~/granted"]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    };

    assert_eq!(probing.run("fetch", &granted)["granted"], "ok: 200 sunny");
    let after = probing.run("fetch", &Access::default());

    assert_eq!(after["granted"], "refused: NotGranted");
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn a_plugin_that_panicked_is_loaded_again_and_answers() {
    let server = Server::start();
    let probing = Probing::start("panic", &server);
    probing.run("read", &Access::default());
    assert_eq!(probing.calls(), "1");

    let panicked = probing.ask(command("panic"), &Access::default());

    assert!(matches!(panicked, Err(PluginFailure::Unreadable(_))));
    assert_eq!(probing.calls(), "0");
}

#[test]
fn a_host_that_was_granted_is_fetched_once_and_a_redirect_is_not_followed() {
    let server = Server::start();
    let hosts = scope([LOCAL_HOST]);

    let fetched = network::fetch(
        &request(&server.url("/")),
        &hosts,
        &BTreeSet::new(),
        None,
        &Internet,
    )
    .unwrap();
    assert_eq!((fetched.status, fetched.body.as_str()), (200, "sunny"));

    let redirected = network::fetch(
        &request(&server.url("/redirect")),
        &hosts,
        &BTreeSet::new(),
        None,
        &Internet,
    )
    .unwrap();
    assert_eq!(redirected.status, 302);
    assert_eq!(
        server.requests(),
        ["GET / HTTP/1.1", "GET /redirect HTTP/1.1"]
    );
}

#[test]
fn a_body_past_the_limit_and_a_server_that_never_answers_are_refused() {
    let server = Server::start();
    let hosts = scope([LOCAL_HOST]);

    assert_eq!(
        network::fetch(
            &request(&server.url("/large")),
            &hosts,
            &BTreeSet::new(),
            None,
            &Internet
        ),
        Err(Refusal::TooLarge)
    );
    let asked = Instant::now();
    assert_eq!(
        network::fetch(
            &request(&server.url("/silent")),
            &hosts,
            &BTreeSet::new(),
            Some(SHORT_TIME),
            &Internet
        ),
        Err(Refusal::Failed)
    );
    assert!(asked.elapsed() < Duration::from_secs(2));
}

#[test]
fn a_request_to_a_server_that_never_answers_ends_in_time_for_the_plugin_to_answer() {
    let server = Server::start();
    let probing = Probing::start("silent", &server);
    fs::write(
        probing.folder.path().join("home/granted/endpoint.txt"),
        server.url("/silent"),
    )
    .unwrap();
    let access = Access {
        hosts: scope([LOCAL_HOST]),
        paths: scope(["~/granted"]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    };
    assert!(probing.ask(Question::Indicator, &access).is_ok());
    let asked = Instant::now();

    let fetched = probing.run("fetch", &access);

    assert_eq!(fetched["granted"], "refused: Failed");
    assert!(asked.elapsed() >= TIME_LIMIT / 2);
    assert!(asked.elapsed() < TIME_LIMIT * 2);
}

#[test]
fn a_host_that_was_not_granted_is_never_contacted() {
    let server = Server::start();
    let port = server.port();

    for (url, granted) in [
        (server.url("/"), "example.com"),
        (format!("http://localhost:{port}/"), LOCAL_HOST),
        (format!("http://example.com@127.0.0.1:{port}/"), LOCAL_HOST),
        (format!("http://127.0.0.1.example.com:{port}/"), LOCAL_HOST),
    ] {
        assert_eq!(
            network::fetch(
                &request(&url),
                &scope([granted]),
                &BTreeSet::new(),
                Some(SHORT_TIME),
                &Internet
            ),
            Err(Refusal::NotAllowed),
            "{url}"
        );
    }
    assert_eq!(server.requests(), Vec::<String>::new());
}

#[test]
fn only_https_on_its_own_port_reaches_a_host_that_is_not_local() {
    let hosts = scope([
        "example.com",
        "10.0.0.1",
        "169.254.169.254",
        "192.168.1.1",
        "127.0.0.2",
        "[::7f00:1]",
        "[::ffff:0:7f00:1]",
        "[2002:7f00:1::]",
        "[64:ff9b:1::7f00:1]",
    ]);

    for url in [
        "http://example.com/",
        "https://example.com:8443/",
        "https://user:secret@example.com/",
        "ftp://example.com/",
        "file:///etc/hosts",
        "example.com/usage",
        "https://other.example.com/",
        "https://10.0.0.1/",
        "https://169.254.169.254/latest/meta-data",
        "https://192.168.1.1/",
        "http://127.0.0.2:9/",
        "https://127.0.0.2/",
        "https://[::7f00:1]/",
        "https://[::ffff:0:7f00:1]/",
        "https://[2002:7f00:1::]/",
        "https://[64:ff9b:1::7f00:1]/",
    ] {
        assert_eq!(
            network::fetch(
                &request(url),
                &hosts,
                &BTreeSet::new(),
                Some(SHORT_TIME),
                &Internet
            ),
            Err(Refusal::NotAllowed),
            "{url}"
        );
    }
    for (name, value) in [
        ("Host", "internal"),
        ("Content-Length", "20"),
        ("Transfer-Encoding", "chunked"),
        ("connection", "upgrade"),
        ("Upgrade", "websocket"),
    ] {
        let mut disguised = request("https://example.com/");
        disguised.headers.insert(name.to_owned(), value.to_owned());
        assert_eq!(
            network::fetch(
                &disguised,
                &hosts,
                &BTreeSet::new(),
                Some(SHORT_TIME),
                &Internet
            ),
            Err(Refusal::NotAllowed),
            "{name}"
        );
    }
}

#[test]
fn a_file_is_read_only_inside_what_was_granted() {
    let temporary = TemporaryFolder::new("grant-reading");
    let home = furnished(temporary.path(), "http://127.0.0.1:9/");
    let granted = scope(["~/granted", "~/notes.txt", "~/missing"]);
    let read = |path: &str| {
        let request = FileRequest {
            path: path.to_owned(),
            from: None,
        };
        files::read(&request, &within(&granted), Some(&home)).map(|content| content.text)
    };

    assert_eq!(
        read("~/granted/endpoint.txt").as_deref(),
        Ok("http://127.0.0.1:9/")
    );
    assert_eq!(read("~/granted/nested/deep.txt").as_deref(), Ok("deep"));
    assert_eq!(read("~/notes.txt").as_deref(), Ok("notes"));
    for outside in [
        "~/secret.txt",
        "~/nothing-here.txt",
        "~/granted/../secret.txt",
        "~/granted/nested/../../secret.txt",
        "~/granted/link.txt",
        "~/granted/linked/secret.txt",
        "~/granted-too/file.txt",
        "~",
        "~/",
        "/etc/hosts",
        "granted/endpoint.txt",
        "",
        "~/granted/absent.txt",
        "~/granted/linked/absent.txt",
        "~/missing",
        "~/notes.txt/more",
    ] {
        assert_eq!(read(outside), Err(Refusal::NotAllowed), "{outside:?}");
    }
    assert_eq!(read("~/granted/large.txt"), Err(Refusal::TooLarge));
    for unreadable in ["~/granted", "~/granted/binary"] {
        assert_eq!(read(unreadable), Err(Refusal::Failed), "{unreadable}");
    }
}

#[test]
fn a_window_of_a_file_of_any_size_is_read_in_whole_characters() {
    let temporary = TemporaryFolder::new("grant-window");
    let home = furnished(temporary.path(), "http://127.0.0.1:9/");
    let accented = "aé".repeat(400_000);
    fs::write(home.join("granted/accented.txt"), &accented).unwrap();
    let granted = scope(["~/granted"]);
    let window = |path: &str, from: u64| {
        let request = FileRequest {
            path: path.to_owned(),
            from: Some(from),
        };
        files::read(&request, &within(&granted), Some(&home)).map(|content| content.text)
    };

    let first = window("~/granted/accented.txt", 0).unwrap();
    assert_eq!(first.len(), 1024 * 1024);
    assert!(accented.starts_with(&first));
    let cut = window("~/granted/accented.txt", 1).unwrap();
    assert_eq!(cut.len(), 1024 * 1024 - 1);
    assert!(cut.starts_with("éa") && cut.ends_with('a'));
    let inside = window("~/granted/accented.txt", 2).unwrap();
    assert!(inside.starts_with("aéa"));
    assert_eq!(
        window("~/granted/accented.txt", 1024 * 1024).unwrap(),
        accented[1024 * 1024..]
    );
    assert_eq!(
        window("~/granted/accented.txt", 10_000_000).as_deref(),
        Ok("")
    );
    assert_eq!(window("~/granted/large.txt", 1).unwrap().len(), 1024 * 1024);
    fs::write(home.join("granted/continued.txt"), [0x80; 8]).unwrap();
    fs::write(home.join("granted/unfinished.txt"), [b'a', 0xc3]).unwrap();
    assert_eq!(window("~/granted/continued.txt", 0), Err(Refusal::Failed));
    assert_eq!(window("~/granted/unfinished.txt", 0), Err(Refusal::Failed));
    assert_eq!(window("~/granted/binary", 0), Err(Refusal::Failed));
    assert_eq!(window("~/secret.txt", 0), Err(Refusal::NotAllowed));
    assert_eq!(window("~/granted", 0), Err(Refusal::Failed));
}

#[test]
fn nothing_is_read_without_a_home_or_a_grant() {
    let temporary = TemporaryFolder::new("grant-homeless");
    let home = furnished(temporary.path(), "http://127.0.0.1:9/");
    let request = FileRequest {
        path: "~/granted/endpoint.txt".to_owned(),
        from: None,
    };

    assert_eq!(
        files::read(&request, &within(&scope(["~/granted"])), None),
        Err(Refusal::Failed)
    );
    assert_eq!(
        files::read(&request, &Access::default(), Some(&home)),
        Err(Refusal::NotAllowed)
    );
    assert_eq!(
        files::read(
            &request,
            &within(&scope(["/", "~", "~/..", "granted"])),
            Some(&home)
        ),
        Err(Refusal::NotAllowed)
    );
}

#[test]
fn a_folder_the_user_chose_is_read_by_its_name_and_nothing_around_it() {
    let temporary = TemporaryFolder::new("grant-chosen");
    let home = furnished(temporary.path(), "http://127.0.0.1:9/");
    let chosen = Access {
        folders: BTreeMap::from([(FolderName("work".to_owned()), "~/granted".to_owned())]),
        ..Access::default()
    };
    let read = |path: &str, access: &Access| {
        let request = FileRequest {
            path: path.to_owned(),
            from: None,
        };
        files::read(&request, access, Some(&home)).map(|content| content.text)
    };
    let list = |path: &str| {
        let request = FolderRequest {
            path: path.to_owned(),
        };
        files::list(&request, &chosen, Some(&home)).map(|content| content.entries.len())
    };

    assert_eq!(
        read("@work/endpoint.txt", &chosen).as_deref(),
        Ok("http://127.0.0.1:9/")
    );
    assert_eq!(
        read("@work/nested/deep.txt", &chosen).as_deref(),
        Ok("deep")
    );
    assert!(list("@work").is_ok_and(|count| count > 0));
    assert!(list("@work/").is_ok_and(|count| count > 0));
    assert_eq!(
        read("@work/endpoint.txt", &Access::default()),
        Err(Refusal::NotGranted)
    );
    assert_eq!(
        read("@other/endpoint.txt", &chosen),
        Err(Refusal::NotGranted)
    );
    assert_eq!(
        read("@Work/endpoint.txt", &chosen),
        Err(Refusal::NotGranted)
    );
    for outside in [
        "@work/../secret.txt",
        "@work/nested/../../secret.txt",
        "@work/link.txt",
        "@work/linked/secret.txt",
        "@work/large.txt",
        "~/granted/endpoint.txt",
        "~/secret.txt",
    ] {
        assert_ne!(
            read(outside, &chosen).ok(),
            Some("secret".to_owned()),
            "{outside}"
        );
    }
    assert_eq!(
        read("@work/../secret.txt", &chosen),
        Err(Refusal::NotAllowed)
    );
    assert_eq!(read("@work/link.txt", &chosen), Err(Refusal::NotAllowed));
    assert_eq!(
        read("@work/linked/secret.txt", &chosen),
        Err(Refusal::NotAllowed)
    );
    assert_eq!(
        read("~/granted/endpoint.txt", &chosen),
        Err(Refusal::NotAllowed)
    );
    assert_eq!(read("@work/large.txt", &chosen), Err(Refusal::TooLarge));

    fs::rename(home.join("granted"), home.join("moved")).unwrap();
    std::os::unix::fs::symlink(home.join("moved"), home.join("granted")).unwrap();
    assert_eq!(
        read("@work/endpoint.txt", &chosen),
        Err(Refusal::NotAllowed)
    );
    fs::remove_file(home.join("granted")).unwrap();
    std::os::unix::fs::symlink(temporary.path().join("elsewhere"), home.join("granted")).unwrap();
    assert_eq!(read("@work/secret.txt", &chosen), Err(Refusal::NotAllowed));
}

#[test]
fn a_folder_is_chosen_only_under_the_home_folder_and_kept_where_it_leads() {
    let temporary = TemporaryFolder::new("grant-choosing");
    let home = furnished(temporary.path(), "http://127.0.0.1:9/");
    std::os::unix::fs::symlink(home.join("granted/nested"), home.join("shortcut")).unwrap();
    std::os::unix::fs::symlink(temporary.path().join("elsewhere"), home.join("away")).unwrap();
    let chosen = |path: PathBuf| files::chosen(&path, Some(&home));

    assert_eq!(chosen(home.join("granted")), Ok("~/granted".to_owned()));
    assert_eq!(
        chosen(home.join("granted/nested")),
        Ok("~/granted/nested".to_owned())
    );
    assert_eq!(
        chosen(home.join("shortcut")),
        Ok("~/granted/nested".to_owned())
    );
    assert_eq!(
        chosen(home.join("granted/..")),
        Err(FolderRefusal::WholeHome)
    );
    assert_eq!(chosen(home.clone()), Err(FolderRefusal::WholeHome));
    assert_eq!(chosen(home.join("away")), Err(FolderRefusal::OutsideHome));
    assert_eq!(
        chosen(temporary.path().join("elsewhere")),
        Err(FolderRefusal::OutsideHome)
    );
    assert_eq!(chosen(PathBuf::from("/")), Err(FolderRefusal::OutsideHome));
    assert_eq!(
        chosen(home.join("secret.txt")),
        Err(FolderRefusal::NotAFolder)
    );
    assert_eq!(chosen(home.join("missing")), Err(FolderRefusal::NotAFolder));
    assert_eq!(
        files::chosen(&home.join("granted"), None),
        Err(FolderRefusal::NotAFolder)
    );
}

#[test]
fn a_folder_is_listed_only_inside_what_was_granted_and_within_its_count() {
    let temporary = TemporaryFolder::new("grant-listing");
    let home = furnished(temporary.path(), "http://127.0.0.1:9/");
    let crowded = home.join("granted/crowded");
    fs::create_dir(&crowded).unwrap();
    for index in 0..=4096 {
        File::create(crowded.join(index.to_string())).unwrap();
    }
    std::os::unix::fs::symlink(temporary.path().join("elsewhere"), home.join("chosen")).unwrap();
    let granted = scope(["~/granted", "~/chosen"]);
    let list = |path: &str| {
        let request = FolderRequest {
            path: path.to_owned(),
        };
        files::list(&request, &within(&granted), Some(&home)).map(|content| content.entries)
    };

    let nested = list("~/granted/nested").unwrap();
    assert_eq!(
        nested
            .iter()
            .map(|entry| (entry.name.as_str(), entry.kind, entry.size))
            .collect::<Vec<_>>(),
        [("deep.txt", EntryKind::File, 4)]
    );
    assert!(nested[0].modified_seconds > 0);
    let kinds: BTreeMap<String, EntryKind> = list("~/granted")
        .unwrap()
        .into_iter()
        .map(|entry| (entry.name, entry.kind))
        .collect();
    assert_eq!(kinds["link.txt"], EntryKind::Other);
    assert_eq!(kinds["linked"], EntryKind::Other);
    assert_eq!(kinds["nested"], EntryKind::Folder);
    let chosen = list("~/chosen").unwrap();
    assert_eq!(chosen[0].name, "secret.txt");
    for outside in [
        "~/",
        "~",
        "~/granted/..",
        "~/granted/linked",
        "~/granted-too",
        "/tmp",
    ] {
        assert_eq!(list(outside), Err(Refusal::NotAllowed), "{outside}");
    }
    assert_eq!(list("~/granted/endpoint.txt"), Err(Refusal::Failed));
    assert_eq!(list("~/granted/crowded"), Err(Refusal::TooLarge));
}

#[test]
fn a_recorded_answer_keeps_only_the_plain_headers_named_whatever_their_case() {
    let recorded = Recorded::default();
    let hosts = scope(["example.com"]);
    let mut asking = request("https://example.com/headers");
    asking.answer_headers = vec!["x-ratelimit-remaining".to_owned(), "x-long".to_owned()];

    let answered = network::fetch(&asking, &hosts, &BTreeSet::new(), None, &recorded).unwrap();

    assert_eq!(
        answered.headers,
        BTreeMap::from([("x-ratelimit-remaining".to_owned(), "42".to_owned())])
    );
    for withheld in ["set-cookie", "set-cookie2"] {
        asking.answer_headers = vec![withheld.to_owned()];
        assert_eq!(
            network::fetch(&asking, &hosts, &BTreeSet::new(), None, &recorded),
            Err(Refusal::NotAllowed),
            "{withheld}"
        );
    }
}

#[test]
fn a_network_given_to_the_host_is_asked_only_what_was_granted_and_within_its_size() {
    let recorded = Recorded::default();
    let hosts = scope(["example.com"]);

    assert_eq!(
        network::fetch(
            &request("https://example.com/small"),
            &hosts,
            &BTreeSet::new(),
            None,
            &recorded
        ),
        Ok(NetworkResponse {
            status: 200,
            body: "small".to_owned(),
            headers: BTreeMap::new(),
        })
    );
    assert_eq!(
        network::fetch(
            &request("https://example.com/large"),
            &hosts,
            &BTreeSet::new(),
            None,
            &recorded
        ),
        Err(Refusal::TooLarge)
    );
    for url in [
        "https://other.com/",
        "http://example.com/",
        "https://example.com:8443/",
    ] {
        assert_eq!(
            network::fetch(&request(url), &hosts, &BTreeSet::new(), None, &recorded),
            Err(Refusal::NotAllowed),
            "{url}"
        );
    }
    assert_eq!(
        *recorded.asked.lock().unwrap(),
        ["https://example.com/small", "https://example.com/large"]
    );
}

#[derive(Default)]
struct Ticking {
    ticks: AtomicU64,
}

impl Clock for Ticking {
    fn now(&self) -> Result<Moment, Refusal> {
        Ok(Moment {
            seconds: self.ticks.fetch_add(1, Ordering::SeqCst),
            offset_seconds: 0,
        })
    }
}

#[derive(Default)]
struct Recorded {
    asked: Mutex<Vec<String>>,
}

impl Network for Recorded {
    fn fetch(
        &self,
        request: &NetworkRequest,
        _is_local: bool,
        _time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        let credential = request
            .headers
            .get("authorization")
            .map(|value| format!(" authorization={value}"))
            .unwrap_or_default();
        self.asked.lock().unwrap().push(match &request.post {
            Some(post) => format!("POST {} {}{credential}", request.url, post.body),
            None => format!("{}{credential}", request.url),
        });
        let body = if request.url.ends_with("/large") {
            "x".repeat(LARGE_FILE_SIZE as usize)
        } else {
            "small".to_owned()
        };
        let headers = if request.url.ends_with("/headers") {
            BTreeMap::from([
                ("X-RateLimit-Remaining".to_owned(), "42".to_owned()),
                ("x-long".to_owned(), "a".repeat(257)),
                ("x-unasked".to_owned(), "hello".to_owned()),
                ("Set-Cookie".to_owned(), "session=secret".to_owned()),
            ])
        } else {
            BTreeMap::new()
        };
        Ok(NetworkResponse {
            status: 200,
            body,
            headers,
        })
    }
}

struct Probing {
    host: ExtismPluginHost,
    reports: Reports,
    folder: TemporaryFolder,
}

impl Probing {
    fn start(name: &str, server: &Server) -> Self {
        let folder = TemporaryFolder::new(&format!("grant-{name}"));
        let home = furnished(folder.path(), &server.url("/"));
        let plugins = folder.path().join("plugins");
        fs::create_dir(&plugins).unwrap();
        fs::write(plugins.join("probe.wasm"), fixture::probe()).unwrap();
        let (sink, reports) = listening();
        let host =
            ExtismPluginHost::new(plugins, Some(home), Arc::new(CredentialMemory::default()));
        host.start(sink);
        assert!(matches!(reports.next(), PluginReport::Found(_)));
        reports.described(1);
        Self {
            host,
            reports,
            folder,
        }
    }

    fn ask(&self, question: Question, access: &Access) -> Result<Answer, PluginFailure> {
        self.host.perform(PluginTask::Ask {
            identifier: named("probe"),
            generation: 1,
            question,
            access: access.clone(),
            situation: Situation::default(),
        });
        self.reports.answer().2
    }

    fn run(&self, picked: &str, access: &Access) -> BTreeMap<String, String> {
        let Ok(Answer::Command(Some(panel))) = self.ask(command(picked), access) else {
            panic!("the probe did not answer `{picked}` with a panel");
        };
        let [Block::Rows(rows)] = panel.blocks.as_slice() else {
            panic!("the probe did not answer `{picked}` with rows");
        };
        rows.iter()
            .map(|row| (row.title.clone(), row.value.clone().unwrap_or_default()))
            .collect()
    }

    fn calls(&self) -> String {
        match self.ask(Question::Indicator, &Access::default()) {
            Ok(Answer::Indicator(Some(Indicator { value, .. }))) => value,
            other => panic!("the probe answered {other:?}"),
        }
    }
}

fn furnished(folder: &Path, endpoint: &str) -> std::path::PathBuf {
    let home = folder.join("home");
    let elsewhere = folder.join("elsewhere");
    fs::create_dir_all(home.join("granted/nested")).unwrap();
    fs::create_dir_all(home.join("granted-too")).unwrap();
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(home.join("granted/endpoint.txt"), endpoint).unwrap();
    fs::write(home.join("granted/nested/deep.txt"), "deep").unwrap();
    fs::write(home.join("granted/binary"), [0xff, 0xfe, 0x00]).unwrap();
    fs::write(home.join("granted-too/file.txt"), "another folder").unwrap();
    fs::write(home.join("notes.txt"), "notes").unwrap();
    fs::write(home.join("secret.txt"), "secret").unwrap();
    fs::write(elsewhere.join("secret.txt"), "secret").unwrap();
    File::create(home.join("granted/large.txt"))
        .unwrap()
        .set_len(LARGE_FILE_SIZE)
        .unwrap();
    std::os::unix::fs::symlink(home.join("secret.txt"), home.join("granted/link.txt")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, home.join("granted/linked")).unwrap();
    home
}

fn told_time(value: &str) -> [i64; 3] {
    let told: Vec<i64> = value
        .strip_prefix("ok: ")
        .unwrap_or(value)
        .split(' ')
        .map(|number| number.parse().unwrap())
        .collect();
    told.try_into().unwrap()
}

fn request(url: &str) -> NetworkRequest {
    NetworkRequest {
        url: url.to_owned(),
        headers: BTreeMap::new(),
        answer_headers: Vec::new(),
        post: None,
    }
}

fn command(identifier: &str) -> Question {
    Question::Command(CommandIdentifier(identifier.to_owned()))
}

fn within(paths: &BTreeSet<String>) -> Access {
    Access {
        paths: paths.clone(),
        ..Access::default()
    }
}

fn scope<const COUNT: usize>(entries: [&str; COUNT]) -> BTreeSet<String> {
    entries.into_iter().map(str::to_owned).collect()
}
