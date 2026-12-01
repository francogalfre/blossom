use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, Indicator, Link, LoadedPlugin, Moment,
    NetworkResponse, Panel, PluginFailure, Question, Recorded, Row, SettingKey, TemporaryFolder,
};

const PACKAGE: &str = "blossom-releases";
const HOST: &str = "api.github.com";
const PAGES: &str = "github.com";
const CLAUDE: &str = "https://api.github.com/repos/anthropics/claude-code/releases/latest";
const CODEX: &str = "https://api.github.com/repos/openai/codex/releases/latest";
const GEMINI: &str = "https://api.github.com/repos/google-gemini/gemini-cli/releases/latest";
const LIMITED: &str = r#"{"message":"API rate limit exceeded for 203.0.113.7. (But here's the good news: Authenticated requests get a higher rate limit.)","documentation_url":"https://docs.github.com/rest/overview/resources-in-the-rest-api#rate-limiting"}"#;
const LARGE_BODY_SIZE: usize = 2 * 1024 * 1024;
const NEARLY_LARGE_BODY_SIZE: usize = 1000 * 1000;
const ASKS_BEFORE_READING_AGAIN: usize = 30;
const HANGING: Duration = Duration::from_secs(5);

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_for_exactly_the_api_and_the_pages_of_github_and_nothing_else() {
    let (_home, releases, _network) = loaded(&[]);
    let description = releases.description();

    assert_eq!(description.display_name, "Releases");
    assert_eq!(description.asks, granted());
    assert!(description.contributions.has_indicator);
    assert!(description.contributions.has_panel);
    assert_eq!(
        description
            .contributions
            .commands
            .iter()
            .map(|command| (command.identifier.0.as_str(), command.title.as_str()))
            .collect::<Vec<_>>(),
        [("refresh", "Refresh")]
    );
}

#[test]
fn without_the_network_it_reaches_nothing_and_says_what_it_needs() {
    let (_home, releases, network) = loaded(&recorded());

    assert_eq!(
        releases.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(said("Needs the network"))))
    );
    let panel = panel(&releases, &Access::default());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Turn on its network in Settings to check")
    );
    assert_eq!(values(&panel), ["Not checked"; 3]);
    assert!(links(&panel).is_empty());
    assert!(network.asked().is_empty());
}

#[test]
fn with_the_network_it_names_the_newest_release_and_its_date_as_github_gives_it() {
    let (_home, releases, network) = loaded(&recorded());

    assert_eq!(
        releases.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said(
            "Claude Code 2.1.333, 2026-11-30"
        ))))
    );
    let panel = panel(&releases, &granted());
    assert_eq!(
        rows(&panel),
        [
            (
                "Claude Code",
                "anthropics/claude-code, 2026-11-30",
                "2.1.333"
            ),
            ("Codex", "openai/codex, 2026-11-24", "0.172.0"),
            (
                "Gemini CLI",
                "google-gemini/gemini-cli, 2026-11-24",
                "0.71.1"
            ),
        ]
    );
    assert_eq!(
        links(&panel),
        [
            (
                "The latest release of Claude Code",
                "https://github.com/anthropics/claude-code/releases/latest"
            ),
            (
                "The latest release of Codex",
                "https://github.com/openai/codex/releases/latest"
            ),
            (
                "The latest release of Gemini CLI",
                "https://github.com/google-gemini/gemini-cli/releases/latest"
            ),
        ]
    );
    assert_eq!(network.asked(), [CLAUDE, CODEX, GEMINI]);
}

#[test]
fn a_grant_of_the_api_alone_leaves_its_links_without_a_host_and_its_panel_is_refused() {
    let (_home, releases, _network) = loaded(&recorded());
    let older = Access {
        hosts: BTreeSet::from([HOST.to_owned()]),
        ..granted()
    };

    assert!(matches!(
        releases.ask(Question::Panel, &older),
        Err(PluginFailure::Invalid(reason)) if reason.contains("`github.com`")
    ));
}

#[test]
fn it_reads_again_only_after_thirty_looks_or_when_the_user_refreshes() {
    let (_home, releases, network) = loaded(&recorded());

    for _ in 0..ASKS_BEFORE_READING_AGAIN {
        releases.ask(Question::Indicator, &granted()).unwrap();
        releases.ask(Question::Panel, &granted()).unwrap();
    }
    assert_eq!(network.asked().len(), 3);
    releases.ask(Question::Indicator, &granted()).unwrap();
    assert_eq!(network.asked().len(), 6);

    let refreshed = releases.ask(refresh(), &granted());
    let Ok(Answer::Command(Some(panel))) = refreshed else {
        panic!("refresh did not answer with the panel: {refreshed:?}");
    };
    assert_eq!(values(&panel), ["2.1.333", "0.172.0", "0.71.1"]);
    assert_eq!(network.asked().len(), 9);
}

#[test]
fn a_rate_limit_stops_the_reading_and_never_shows_what_github_wrote() {
    let (_home, releases, network) = loaded(&[
        (CLAUDE, 200, include_str!("../fixtures/claude.json")),
        (CODEX, 403, LIMITED),
        (GEMINI, 200, include_str!("../fixtures/gemini.json")),
    ]);
    let (_other_home, other, other_network) = loaded(&[(CLAUDE, 429, LIMITED)]);

    assert_eq!(
        releases.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Rate limited"))))
    );
    let panel = panel(&releases, &granted());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("GitHub answers 60 requests an hour without an account; Refresh later")
    );
    assert_eq!(values(&panel), ["2.1.333", "Rate limited", "Rate limited"]);
    assert_eq!(network.asked(), [CLAUDE, CODEX]);
    assert!(!format!("{panel:?}").contains("203.0.113.7"));

    assert_eq!(
        other.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Rate limited"))))
    );
    other.ask(refresh(), &granted()).unwrap();
    assert_eq!(other_network.asked(), [CLAUDE, CLAUDE]);
}

#[test]
fn a_repository_without_releases_down_broken_or_huge_is_said_and_the_plugin_still_answers() {
    let huge = format!(
        r#"{{"tag_name":"v1.0.0","published_at":"2026-01-01T00:00:00Z","body":"{}"}}"#,
        "x".repeat(LARGE_BODY_SIZE)
    );
    let (_home, releases, _network) = loaded(&[
        (CLAUDE, 404, r#"{"message":"Not Found"}"#),
        (CODEX, 200, &huge),
        (GEMINI, 200, r#"{"tag_name": "#),
    ]);
    let (_other_home, other, _other_network) = loaded(&[
        (CLAUDE, 500, "<html>down</html>"),
        (
            CODEX,
            301,
            r#"{"message":"Moved Permanently","url":"https://elsewhere.example"}"#,
        ),
        (GEMINI, 200, r#"{"tag_name": 7}"#),
    ]);

    assert_eq!(
        releases.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Nothing read"))))
    );
    assert_eq!(
        values(&panel(&releases, &granted())),
        ["No release", "Unreadable", "Unreadable"]
    );
    assert_eq!(
        values(&panel(&other, &granted())),
        ["Unreachable", "Unreachable", "Unreadable"]
    );
}

#[test]
fn a_hostile_release_is_shown_plain_or_left_out_and_so_is_a_date_that_is_not_one() {
    let (_home, releases, _network) = loaded(&[
        (
            CLAUDE,
            200,
            "{\"tag_name\":\"v9.9.9\\u202e\\u0007\\u200b\\u001b[31mevil\",\"published_at\":\"2026-12-01T00:00:00Z\"}",
        ),
        (
            CODEX,
            200,
            &format!(
                r#"{{"tag_name":"{}","published_at":"\u202e2026-12-31T00:00:00Z"}}"#,
                "1".repeat(5000)
            ),
        ),
        (
            GEMINI,
            200,
            r#"{"tag_name":"v0.71.1","published_at":"9999-13-99T00:00:00Z"}"#,
        ),
    ]);
    let (_other_home, other, _other_network) = loaded(&[
        (CLAUDE, 200, r#"{"tag_name":"\u200b\u2066 "}"#),
        (CODEX, 200, r#"{"tag_name":"rust-v0.172.0"}"#),
        (
            GEMINI,
            200,
            r#"{"tag_name":"v0.71.1","published_at":"2026-11-30garbage"}"#,
        ),
    ]);

    assert_eq!(
        releases.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Claude Code 9.9.9 [31mevil"))))
    );
    let panel = panel(&releases, &granted());
    assert_eq!(
        rows(&panel),
        [
            (
                "Claude Code",
                "anthropics/claude-code, 2026-12-01",
                "9.9.9 [31mevil"
            ),
            ("Codex", "openai/codex", "Unreadable"),
            ("Gemini CLI", "google-gemini/gemini-cli", "0.71.1"),
        ]
    );
    assert_eq!(
        other.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Codex 0.172.0"))))
    );
}

#[test]
fn answers_of_the_size_github_sends_for_many_assets_are_read_in_one_call() {
    let asset = r#"{"name":"codex-aarch64-apple-darwin.tar.gz","size":12345678,"browser_download_url":"https://github.com/openai/codex/releases/download/rust-v0.172.0/codex-aarch64-apple-darwin.tar.gz"}"#;
    let assets = vec![asset; NEARLY_LARGE_BODY_SIZE / asset.len()].join(",");
    let body = |tag: &str| {
        format!(
            r#"{{"tag_name":"{tag}","published_at":"2026-11-24T00:03:55Z","assets":[{assets}]}}"#
        )
    };
    let (_home, releases, _network) = loaded(&[
        (CLAUDE, 200, &body("v2.1.333")),
        (CODEX, 200, &body("rust-v0.172.0")),
        (GEMINI, 200, &body("v0.71.1")),
    ]);

    assert_eq!(
        values(&panel(&releases, &granted())),
        ["2.1.333", "0.172.0", "0.71.1"]
    );
}

#[test]
fn a_server_that_hangs_costs_its_request_and_the_plugin_still_answers_in_time() {
    let (_home, releases, network) = slowed(&recorded(), HANGING);

    assert_eq!(
        releases.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Nothing read"))))
    );
    assert_eq!(network.asked(), [CLAUDE]);
    assert_eq!(values(&panel(&releases, &granted())), ["Unreachable"; 3]);
}

#[test]
fn it_stops_before_github_limits_it_and_reads_again_once_the_limit_resets() {
    let home = TemporaryFolder::new("releases-budget");
    let spent = BTreeMap::from([
        ("x-ratelimit-remaining".to_owned(), "0".to_owned()),
        ("x-ratelimit-reset".to_owned(), "1796130000".to_owned()),
        ("set-cookie".to_owned(), "session=secret".to_owned()),
    ]);
    let answers = recorded().map(|(url, status, body)| {
        (
            url.to_owned(),
            NetworkResponse {
                status,
                body: body.to_owned(),
                headers: spent.clone(),
            },
        )
    });
    let network = Arc::new(Recorded::new(answers));
    let releases = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    releases.set_time(Moment {
        seconds: 1_796_126_400,
        offset_seconds: 0,
    });

    let panel = panel(&releases, &granted());
    assert_eq!(values(&panel), ["2.1.333", "Rate limited", "Rate limited"]);
    assert_eq!(network.asked(), [CLAUDE]);

    releases.set_time(Moment {
        seconds: 1_796_130_000,
        offset_seconds: 0,
    });
    let Ok(Answer::Command(Some(refreshed))) = releases.ask(refresh(), &granted()) else {
        panic!("refresh did not answer with a panel");
    };
    assert_eq!(values(&refreshed), ["2.1.333", "0.172.0", "0.71.1"]);
    assert_eq!(network.asked(), [CLAUDE, CLAUDE, CODEX, GEMINI]);
}

#[test]
fn the_repositories_of_its_setting_are_read_and_a_hostile_one_never_leaves_github() {
    let chosen = "https://api.github.com/repos/someone/tool/releases/latest";
    let (_home, releases, network) =
        loaded(&[(chosen, 200, include_str!("../fixtures/claude.json"))]);
    let hostile = [
        "../../users/someone",
        "evil.example.com/x",
        "someone/tool?per_page=100",
        "someone/..",
        "someone@evil.example.com/x",
        "%2e%2e/x",
        "https://evil.example.com/a",
        "someone/tool#fragment",
        "someone/tool/../../../x",
        "someone/tool",
    ]
    .join(" ");
    let with = |value: &str| Access {
        settings: BTreeMap::from([(SettingKey("repositories".to_owned()), value.to_owned())]),
        ..granted()
    };

    let panel = panel(&releases, &with(&hostile));
    assert_eq!(
        rows(&panel),
        [("tool", "someone/tool, 2026-11-30", "2.1.333")]
    );
    assert_eq!(
        links(&panel),
        [(
            "The latest release of tool",
            "https://github.com/someone/tool/releases/latest"
        )]
    );
    assert_eq!(network.asked(), [chosen]);

    let Ok(Answer::Panel(nothing)) = releases.ask(Question::Panel, &with("   ")) else {
        panic!("the panel was not answered");
    };
    assert_eq!(
        nothing.blocks[0],
        Block::Chips(vec!["No repository".to_owned()])
    );
    assert_eq!(
        releases.ask(Question::Indicator, &with("not-a-repository")),
        Ok(Answer::Indicator(Some(said("No repository"))))
    );
    assert_eq!(network.asked(), [chosen]);
}

fn loaded(answers: &[(&str, u16, &str)]) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    slowed(answers, Duration::ZERO)
}

fn slowed(
    answers: &[(&str, u16, &str)],
    wait: Duration,
) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    let home = TemporaryFolder::new("releases");
    let recorded = Recorded::new(answers.iter().map(|(url, status, body)| {
        (
            (*url).to_owned(),
            NetworkResponse {
                status: *status,
                body: (*body).to_owned(),
                headers: Default::default(),
            },
        )
    }));
    let network = Arc::new(recorded.waiting(wait));
    let releases = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    (home, releases, network)
}

fn recorded() -> [(&'static str, u16, &'static str); 3] {
    [
        (CLAUDE, 200, include_str!("../fixtures/claude.json")),
        (CODEX, 200, include_str!("../fixtures/codex.json")),
        (GEMINI, 200, include_str!("../fixtures/gemini.json")),
    ]
}

fn refresh() -> Question {
    Question::Command(CommandIdentifier("refresh".to_owned()))
}

fn granted() -> Access {
    Access {
        hosts: BTreeSet::from([HOST.to_owned(), PAGES.to_owned()]),
        paths: BTreeSet::new(),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}

fn said(value: &str) -> Indicator {
    Indicator {
        label: "Releases".to_owned(),
        value: value.to_owned(),
    }
}

fn panel(releases: &LoadedPlugin, access: &Access) -> Panel {
    match releases.ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn rows(panel: &Panel) -> Vec<(&str, &str, &str)> {
    let (Some(Block::Rows(rows)), Some(Block::Buttons(_))) =
        (panel.blocks.first(), panel.blocks.last())
    else {
        panic!("the panel has no rows and button: {panel:?}");
    };
    rows.iter()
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

fn links(panel: &Panel) -> Vec<(&str, &str)> {
    panel
        .blocks
        .iter()
        .flat_map(|block| match block {
            Block::Links(links) => links.as_slice(),
            _ => &[],
        })
        .map(|Link { label, address }| (label.as_str(), address.text()))
        .collect()
}

fn values(panel: &Panel) -> Vec<&str> {
    rows(panel).into_iter().map(|(_, _, value)| value).collect()
}
