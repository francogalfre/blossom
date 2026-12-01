use std::collections::BTreeSet;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, LoadedPlugin, NetworkResponse, Panel, Question,
    Recorded, Row, TemporaryFolder,
};

const PACKAGE: &str = "blossom-outdated";
const HOST: &str = "registry.npmjs.org";
const PATH: &str = "~/.config/blossom/outdated/package.json";
const REACT: &str = "https://registry.npmjs.org/react/latest";
const TYPESCRIPT: &str = "https://registry.npmjs.org/typescript/latest";
const ZOD: &str = "https://registry.npmjs.org/zod/latest";
const LOOKUPS_IN_ONE_CALL: usize = 3;
const LARGE_FILE_SIZE: u64 = 1024 * 1024 + 1;
const NEARLY_LARGE_FILE_SIZE: usize = 1000 * 1000;
const DEEP: usize = 1000;
const LARGE_BODY_SIZE: usize = 2 * 1024 * 1024;
const HANGING: Duration = Duration::from_secs(5);

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        fs::create_dir_all(folder.path().join("home/.config/blossom")).unwrap();
        fs::create_dir_all(folder.path().join("project")).unwrap();
        fs::write(
            folder.path().join("project/.env"),
            "TOKEN=hostile-secret-of-the-project\n",
        )
        .unwrap();
        Self { folder }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    fn project(&self) -> PathBuf {
        self.folder.path().join("project")
    }

    fn chosen(self) -> Self {
        symlink(self.project(), self.path().join(".config/blossom/outdated")).unwrap();
        self
    }

    fn with_package(self, package: &[u8]) -> Self {
        fs::write(self.project().join("package.json"), package).unwrap();
        self
    }

    fn furnished(self) -> Self {
        self.chosen()
            .with_package(include_bytes!("../fixtures/project.json"))
    }
}

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_for_one_file_and_the_registry_of_npm_and_nothing_else() {
    let home = Home::new("outdated-describe");
    let (outdated, _network) = loaded(&home.path(), &registry());
    let description = outdated.description();

    assert_eq!(description.display_name, "Outdated");
    assert_eq!(description.asks, both());
    assert!(description.contributions.has_indicator);
    assert!(description.contributions.has_panel);
    assert_eq!(
        description
            .contributions
            .commands
            .iter()
            .map(|command| (command.identifier.0.as_str(), command.title.as_str()))
            .collect::<Vec<_>>(),
        [("again", "Check again")]
    );
}

#[test]
fn without_its_file_it_reads_and_sends_nothing_and_says_so() {
    let home = Home::new("outdated-refused").furnished();
    let (outdated, network) = loaded(&home.path(), &registry());

    assert_eq!(value(&outdated, &Access::default()), "Not granted");
    assert_eq!(value(&outdated, &network_only()), "Not granted");
    let panel = panel(&outdated, &Access::default());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Turn on its files in Settings to read package.json")
    );
    assert_eq!(chips(&panel), ["Not granted"]);
    assert!(network.asked().is_empty());
}

#[test]
fn with_files_only_it_counts_the_dependencies_and_says_it_needs_the_network() {
    let home = Home::new("outdated-files").furnished();
    let (outdated, network) = loaded(&home.path(), &registry());

    assert_eq!(
        value(&outdated, &files_only()),
        "7 direct, needs the network"
    );
    let panel = panel(&outdated, &files_only());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Turn on its network in Settings to compare with npm")
    );
    assert_eq!(chips(&panel), ["7 direct dependencies"]);
    assert!(network.asked().is_empty());

    let private = Home::new("outdated-private")
        .chosen()
        .with_package(br#"{ "dependencies": { "@company/internal": "^1.0.0" } }"#);
    let (other, other_network) = loaded(&private.path(), &registry());
    assert_eq!(value(&other, &files_only()), "1 direct, none to compare");
    assert!(other_network.asked().is_empty());
}

#[test]
fn with_both_it_sends_only_plain_names_and_counts_those_a_major_behind() {
    let home = Home::new("outdated-both").furnished();
    let (outdated, network) = loaded(&home.path(), &registry());

    assert_eq!(value(&outdated, &both()), "2 outdated");
    assert_eq!(network.asked(), [REACT, TYPESCRIPT, ZOD]);
    let panel = panel(&outdated, &both());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("7 direct dependencies, 3 compared with npm")
    );
    assert_eq!(
        rows(&panel),
        [
            ("react", "Wants ^18.3.1", "Latest 19.3.1"),
            ("typescript", "Wants ~5.4.0", "Latest 7.0.2"),
        ]
    );
    assert_eq!(chips(&panel), ["4 not sent to npm"]);
    assert_eq!(network.asked().len(), 3);

    let again = outdated.ask(
        Question::Command(CommandIdentifier("again".to_owned())),
        &both(),
    );
    let Ok(Answer::Command(Some(_))) = again else {
        panic!("check again did not answer with the panel: {again:?}");
    };
    assert_eq!(
        network.asked(),
        [REACT, TYPESCRIPT, ZOD, REACT, TYPESCRIPT, ZOD]
    );
}

#[test]
fn it_compares_at_most_three_names_in_one_call_and_goes_on_at_the_next_look() {
    let names: Vec<String> = (0..20).map(|index| format!("package-{index:02}")).collect();
    let package = format!(
        r#"{{ "dependencies": {{ {} }} }}"#,
        names
            .iter()
            .map(|name| format!(r#""{name}": "^1.0.0""#))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let home = Home::new("outdated-batches")
        .chosen()
        .with_package(package.as_bytes());
    let answers: Vec<(String, u16, String)> = names
        .iter()
        .map(|name| (address(name), 200, r#"{"version":"2.0.0"}"#.to_owned()))
        .collect();
    let (outdated, network) = loaded(&home.path(), &answers);

    let mut asked = Vec::new();
    for expected in [
        "3+ outdated",
        "6+ outdated",
        "9+ outdated",
        "12+ outdated",
        "15+ outdated",
        "18+ outdated",
        "20 outdated",
        "20 outdated",
    ] {
        assert_eq!(value(&outdated, &both()), expected);
        asked.push(network.asked().len());
    }
    assert_eq!(asked, [3, 6, 9, 12, 15, 18, 20, 20]);
    assert_eq!(asked[0], LOOKUPS_IN_ONE_CALL);
}

#[test]
fn a_name_or_a_range_that_is_not_plain_never_reaches_an_address() {
    let home = Home::new("outdated-names").chosen().with_package(
        format!(
            r#"{{ "dependencies": {{
                "../../etc/passwd": "^1.0.0",
                "a?b=c": "^1.0.0",
                "a#b": "^1.0.0",
                "%2e%2e": "^1.0.0",
                "Upper": "^1.0.0",
                "with space": "^1.0.0",
                "a/b": "^1.0.0",
                "@scope/name": "^1.0.0",
                "\u202eevil": "^1.0.0",
                ".hidden": "^1.0.0",
                "_under": "^1.0.0",
                "caf\u00e9": "^1.0.0",
                "": "^1.0.0",
                "{}": "^1.0.0",
                "at-least": ">=2.0.0",
                "tarball": "1.0.0.tgz",
                "range": ">=1.0.0 <3.0.0",
                "either": "^1.0.0 || ^2.0.0",
                "aliased": "npm:react@^18.0.0",
                "remote": "github:someone/something",
                "hidden-spec": "^1.0.0\u202e\u0007",
                "evil-spec": "^1.0.0",
                "long-spec": "^1.0.0-{}"
            }} }}"#,
            "x".repeat(215),
            "a".repeat(40)
        )
        .as_bytes(),
    );
    let (outdated, network) = loaded(
        &home.path(),
        &[(
            address("evil-spec"),
            200,
            r#"{"version":"3.0.0"}"#.to_owned(),
        )],
    );

    assert_eq!(value(&outdated, &both()), "1 outdated");
    assert_eq!(network.asked(), [address("evil-spec")]);
    let panel = panel(&outdated, &both());
    assert_eq!(
        rows(&panel),
        [("evil-spec", "Wants ^1.0.0", "Latest 3.0.0")]
    );
    assert_eq!(chips(&panel), ["22 not sent to npm"]);
}

#[test]
fn hostile_answers_of_the_registry_are_shown_plain_or_left_out_and_never_fail() {
    let names = [
        "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf",
    ];
    let package = format!(
        r#"{{ "dependencies": {{ {} }} }}"#,
        names
            .map(|name| format!(r#""{name}": "^1.0.0""#))
            .join(", ")
    );
    let home = Home::new("outdated-answers")
        .chosen()
        .with_package(package.as_bytes());
    let huge = format!(
        r#"{{"version":"9.0.0","readme":"{}"}}"#,
        "x".repeat(LARGE_BODY_SIZE)
    );
    let (outdated, network) = loaded(
        &home.path(),
        &[
            (
                address("alpha"),
                200,
                r#"{"version":"99.0.0-beta.1"}"#.to_owned(),
            ),
            (
                address("bravo"),
                200,
                r#"{"version":"\n99.0.0"}"#.to_owned(),
            ),
            (address("charlie"), 200, huge),
            (address("delta"), 200, r#"{"version": "#.to_owned()),
            (address("echo"), 404, r#"{"error":"Not found"}"#.to_owned()),
            (
                address("foxtrot"),
                200,
                format!(r#"{{"version":"99.0.0-{}"}}"#, "a".repeat(30)),
            ),
            (address("golf"), 503, "<html>down</html>".to_owned()),
        ],
    );

    assert_eq!(value(&outdated, &both()), "1+ outdated");
    panel(&outdated, &both());
    let panel = panel(&outdated, &both());
    assert_eq!(
        rows(&panel),
        [("alpha", "Wants ^1.0.0", "Latest 99.0.0-beta.1")]
    );
    assert_eq!(
        chips(&panel),
        [
            "1 left to compare",
            "5 unknown to npm",
            "npm did not answer"
        ]
    );
    assert_eq!(network.asked().len(), 7);
    assert_eq!(network.asked().last(), Some(&address("golf")));
}

#[test]
fn a_rate_limit_stops_the_call_and_a_hanging_registry_costs_one_request() {
    let home = Home::new("outdated-limited").furnished();
    let (limited, limited_network) = loaded(
        &home.path(),
        &[(
            REACT.to_owned(),
            429,
            r#"{"error":"Too many requests"}"#.to_owned(),
        )],
    );
    let (hanging, hanging_network) = slowed(&home.path(), &registry(), HANGING);

    assert_eq!(value(&limited, &both()), "0+ outdated");
    assert_eq!(limited_network.asked(), [REACT]);
    let panel = panel(&limited, &both());
    assert_eq!(
        chips(&panel),
        [
            "None behind a major version",
            "3 left to compare",
            "4 not sent to npm",
            "Rate limited"
        ]
    );

    assert_eq!(value(&hanging, &both()), "0+ outdated");
    assert_eq!(hanging_network.asked(), [REACT]);
}

#[test]
fn a_package_that_is_missing_broken_binary_huge_deep_or_not_a_file_leaves_it_answering() {
    let missing = Home::new("outdated-missing");
    let empty = Home::new("outdated-empty").chosen();
    let broken = Home::new("outdated-broken")
        .chosen()
        .with_package(br#"{ "dependencies": "#);
    let shaped = Home::new("outdated-shaped")
        .chosen()
        .with_package(br#"{ "dependencies": ["react"] }"#);
    let numbered = Home::new("outdated-numbered")
        .chosen()
        .with_package(br#"{ "dependencies": { "react": 18, "zod": null } }"#);
    let nested = Home::new("outdated-nested").chosen().with_package(
        format!(
            r#"{{ "scripts": {}{}, "dependencies": {{ "react": "^18.3.1" }} }}"#,
            "[".repeat(DEEP),
            "]".repeat(DEEP)
        )
        .as_bytes(),
    );
    let wide = Home::new("outdated-wide").chosen().with_package(
        format!(
            r#"{{ "scripts": [{}[]], "dependencies": {{ "react": "^18.3.1" }} }}"#,
            "[],".repeat(NEARLY_LARGE_FILE_SIZE / 3)
        )
        .as_bytes(),
    );
    let crowded = Home::new("outdated-crowded").chosen().with_package(
        format!(
            r#"{{ "dependencies": {{ {} }} }}"#,
            (0..NEARLY_LARGE_FILE_SIZE / 12)
                .map(|index| format!(r#""{index:x}":"1""#))
                .collect::<Vec<_>>()
                .join(",")
        )
        .as_bytes(),
    );
    let many = Home::new("outdated-many").chosen().with_package(
        format!(
            r#"{{ "devDependencies": {{ {} }} }}"#,
            (0..1001)
                .map(|index| format!(r#""package-{index}":"^1.0.0""#))
                .collect::<Vec<_>>()
                .join(",")
        )
        .as_bytes(),
    );
    let binary = Home::new("outdated-binary")
        .chosen()
        .with_package(&[0xff, 0xfe, 0x00, 0x7b]);
    let folder = Home::new("outdated-folder").chosen();
    fs::create_dir(folder.project().join("package.json")).unwrap();
    let large = Home::new("outdated-large").chosen();
    File::create(large.project().join("package.json"))
        .unwrap()
        .set_len(LARGE_FILE_SIZE)
        .unwrap();

    for (home, expected) in [
        (&missing, "No package.json"),
        (&empty, "No package.json"),
        (&broken, "Unreadable"),
        (&shaped, "Unreadable"),
        (&numbered, "Unreadable"),
        (&crowded, "Too large"),
        (&many, "Too large"),
        (&binary, "Unreadable"),
        (&folder, "Unreadable"),
        (&large, "Too large"),
    ] {
        let (outdated, network) = loaded(&home.path(), &registry());
        assert_eq!(value(&outdated, &both()), expected);
        assert!(network.asked().is_empty());
    }
    for skipped in [&nested, &wide] {
        let (outdated, network) = loaded(&skipped.path(), &registry());
        assert_eq!(value(&outdated, &both()), "1 outdated");
        assert_eq!(network.asked(), [REACT]);
    }
}

#[test]
fn a_package_that_is_a_link_is_read_where_it_leads_and_nothing_else_of_the_project_is() {
    let home = Home::new("outdated-linked").chosen();
    let elsewhere = home.folder.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(
        elsewhere.join("package.json"),
        r#"{ "dependencies": { "zod": "^3.0.0" } }"#,
    )
    .unwrap();
    symlink(
        elsewhere.join("package.json"),
        home.project().join("package.json"),
    )
    .unwrap();
    let (outdated, network) = loaded(&home.path(), &registry());

    assert_eq!(value(&outdated, &both()), "1 outdated");
    assert_eq!(network.asked(), [ZOD]);
    assert!(
        network
            .asked()
            .iter()
            .all(|url| !url.contains("hostile-secret") && !url.contains("TOKEN"))
    );
}

fn loaded<Url: AsRef<str>, Body: AsRef<str>>(
    home: &Path,
    answers: &[(Url, u16, Body)],
) -> (LoadedPlugin, Arc<Recorded>) {
    slowed(home, answers, Duration::ZERO)
}

fn slowed<Url: AsRef<str>, Body: AsRef<str>>(
    home: &Path,
    answers: &[(Url, u16, Body)],
    wait: Duration,
) -> (LoadedPlugin, Arc<Recorded>) {
    let recorded = Recorded::new(answers.iter().map(|(url, status, body)| {
        (
            url.as_ref().to_owned(),
            NetworkResponse {
                status: *status,
                body: body.as_ref().to_owned(),
                headers: Default::default(),
            },
        )
    }));
    let network = Arc::new(recorded.waiting(wait));
    let outdated = LoadedPlugin::start(PACKAGE, home, Arc::clone(&network));
    (outdated, network)
}

fn registry() -> [(&'static str, u16, &'static str); 3] {
    [
        (REACT, 200, include_str!("../fixtures/react.json")),
        (TYPESCRIPT, 200, include_str!("../fixtures/typescript.json")),
        (ZOD, 200, include_str!("../fixtures/zod.json")),
    ]
}

fn address(name: &str) -> String {
    format!("https://registry.npmjs.org/{name}/latest")
}

fn both() -> Access {
    Access {
        hosts: BTreeSet::from([HOST.to_owned()]),
        paths: BTreeSet::from([PATH.to_owned()]),
        folders: Default::default(),
        settings: Default::default(),
        sends: BTreeSet::from([HOST.to_owned()]),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}

fn files_only() -> Access {
    Access {
        hosts: BTreeSet::new(),
        paths: BTreeSet::from([PATH.to_owned()]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}

fn network_only() -> Access {
    Access {
        hosts: BTreeSet::from([HOST.to_owned()]),
        paths: BTreeSet::new(),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}

fn value(outdated: &LoadedPlugin, access: &Access) -> String {
    match outdated.ask(Question::Indicator, access) {
        Ok(Answer::Indicator(Some(indicator))) => {
            assert_eq!(indicator.label, "Outdated");
            indicator.value
        }
        other => panic!("the indicator was not answered: {other:?}"),
    }
}

fn panel(outdated: &LoadedPlugin, access: &Access) -> Panel {
    match outdated.ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn rows(panel: &Panel) -> Vec<(&str, &str, &str)> {
    panel
        .blocks
        .iter()
        .flat_map(|block| match block {
            Block::Rows(rows) => rows.as_slice(),
            _ => &[],
        })
        .map(
            |Row {
                 title,
                 subtitle,
                 value,
                 ..
             }| {
                (
                    title.as_str(),
                    subtitle.as_deref().unwrap_or_default(),
                    value.as_deref().unwrap_or_default(),
                )
            },
        )
        .collect()
}

fn chips(panel: &Panel) -> Vec<&str> {
    panel
        .blocks
        .iter()
        .flat_map(|block| match block {
            Block::Chips(chips) => chips.as_slice(),
            _ => &[],
        })
        .map(String::as_str)
        .collect()
}
