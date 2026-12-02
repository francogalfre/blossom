use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, Credential, CredentialKind, Indicator, Link,
    LoadedPlugin, Moment, NetworkResponse, Panel, Question, Recorded, Row, SettingKey, StageStatus,
    TemporaryFolder,
};

const PACKAGE: &str = "blossom-reviews";
const HOST: &str = "api.github.com";
const PAGES: &str = "github.com";
const ENDPOINT: &str = "https://api.github.com/graphql";
const TOKEN: &str = "github_pat_0123456789abcdefTEST";
const QUERY: &str = "query($waiting: String!, $yours: String!) { waiting: search(query: $waiting, type: ISSUE, first: 20) { issueCount nodes { ... on PullRequest { number title updatedAt isDraft repository { nameWithOwner } } } } yours: search(query: $yours, type: ISSUE, first: 20) { issueCount nodes { ... on PullRequest { number title updatedAt isDraft reviewDecision statusCheckRollup { state } repository { nameWithOwner } } } } }";
const WAITING: &str = "is:pr is:open archived:false review-requested:@me sort:updated-desc";
const YOURS: &str = "is:pr is:open archived:false author:@me sort:updated-desc";
const NOON: Moment = Moment {
    seconds: 1_796_212_800,
    offset_seconds: 0,
};

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_reads_and_sends_to_the_api_with_a_bearer_token_and_only_links_to_the_pages() {
    let (_home, reviews, _network) = loaded(200, include_str!("../fixtures/pulls.json"));
    let description = reviews.description();

    assert_eq!(description.display_name, "Reviews");
    assert_eq!(
        description.asks.hosts,
        BTreeSet::from([HOST.to_owned(), PAGES.to_owned()])
    );
    assert_eq!(description.asks.sends, BTreeSet::from([HOST.to_owned()]));
    assert_eq!(
        description.asks.sends_with_credential,
        BTreeSet::from([HOST.to_owned()])
    );
    assert_eq!(
        description.credentials,
        [
            Credential {
                host: HOST.to_owned(),
                kind: CredentialKind::Bearer,
            },
            Credential {
                host: PAGES.to_owned(),
                kind: CredentialKind::Bearer,
            },
        ]
    );
    assert!(description.asks.paths.is_empty());
    assert_eq!(description.settings.len(), 1);
    assert_eq!(description.settings[0].key, SettingKey("within".to_owned()));
}

#[test]
fn without_the_network_it_sends_nothing_and_says_so() {
    let (_home, reviews, network) = loaded(200, include_str!("../fixtures/pulls.json"));
    reviews.keep_credential(HOST, TOKEN);

    assert_eq!(
        reviews.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(said("Needs the network"))))
    );
    assert_eq!(
        panel(&reviews, &Access::default()).blocks[0],
        Block::Chips(vec!["Needs the network".to_owned()])
    );
    assert!(network.sent().is_empty());
}

#[test]
fn one_request_answers_the_indicator_and_the_panel_with_both_groups() {
    let (_home, reviews, network) = loaded(200, include_str!("../fixtures/pulls.json"));
    reviews.keep_credential(HOST, TOKEN);

    let indicator = reviews.ask(Question::Indicator, &trusted());
    let panel = panel(&reviews, &trusted());

    assert_eq!(
        indicator,
        Ok(Answer::Indicator(Some(said("2 to review, 1 failing"))))
    );
    assert_eq!(panel.blocks.len(), 7);
    assert_eq!(
        panel.blocks[..2],
        [
            Block::Chips(vec!["Waiting for your review: 2".to_owned()]),
            Block::Rows(vec![
                row(
                    "Read the settings once per call",
                    "example-org/service #128, updated 2 hours ago",
                    None,
                    None,
                ),
                row(
                    "Document the cache",
                    "example-org/handbook #7, updated 3 days ago",
                    Some("Draft"),
                    None,
                ),
            ]),
        ]
    );
    assert_eq!(
        links(&panel.blocks[2]),
        [
            (
                "example-org/service #128",
                "https://github.com/example-org/service/pull/128"
            ),
            (
                "example-org/handbook #7",
                "https://github.com/example-org/handbook/pull/7"
            ),
        ]
    );
    assert_eq!(
        panel.blocks[3..5],
        [
            Block::Chips(vec!["Yours: 3".to_owned()]),
            Block::Rows(vec![
                row(
                    "Try a smaller image",
                    "example-user/notes #9, updated just now",
                    Some("Draft, checks running"),
                    Some(StageStatus::Working),
                ),
                row(
                    "Retry the upload once",
                    "example-org/service #131, updated 45 minutes ago",
                    Some("Checks failing, changes requested"),
                    Some(StageStatus::Failed),
                ),
                row(
                    "Add a page for the release notes",
                    "example-user/notes #42, updated 20 hours ago",
                    Some("Checks passing, approved"),
                    Some(StageStatus::Completed),
                ),
            ]),
        ]
    );
    assert_eq!(
        links(&panel.blocks[5]),
        [
            (
                "example-user/notes #9",
                "https://github.com/example-user/notes/pull/9"
            ),
            (
                "example-org/service #131",
                "https://github.com/example-org/service/pull/131"
            ),
            (
                "example-user/notes #42",
                "https://github.com/example-user/notes/pull/42"
            ),
        ]
    );
    assert!(matches!(panel.blocks[6], Block::Buttons(_)));
    let sent = network.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "POST");
    assert_eq!(sent[0].url, ENDPOINT);
    assert_eq!(sent[0].content_type.as_deref(), Some("application/json"));
    assert_eq!(sent[0].body.as_deref(), Some(body("").as_str()));
    assert_eq!(
        sent[0].headers.get("authorization").map(String::as_str),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    assert!(!format!("{indicator:?}{panel:?}").contains(TOKEN));
}

#[test]
fn without_the_grant_to_send_with_its_token_the_post_goes_without_it_and_it_asks_for_it() {
    let (_home, reviews, network) = loaded(401, include_str!("../fixtures/unauthenticated.json"));
    reviews.keep_credential(HOST, TOKEN);
    let untrusted = Access {
        sends_with_credential: BTreeSet::new(),
        ..trusted()
    };

    assert_eq!(
        reviews.ask(Question::Indicator, &untrusted),
        Ok(Answer::Indicator(Some(said("Needs its token"))))
    );
    assert_eq!(
        panel(&reviews, &untrusted).blocks[0],
        Block::Chips(vec!["Needs its token".to_owned()])
    );
    let sent = network.sent();
    assert_eq!(sent.len(), 1);
    assert!(!sent[0].headers.contains_key("authorization"));
}

#[test]
fn its_setting_narrows_both_searches_to_owners_and_repositories_written_as_github_writes_them() {
    let (_home, reviews, network) = loaded(200, include_str!("../fixtures/pulls.json"));
    let within = Access {
        settings: BTreeMap::from([(
            SettingKey("within".to_owned()),
            "example-org ../etc example-user/notes repo:other/x a/b/c".to_owned(),
        )]),
        ..trusted()
    };

    reviews
        .ask(Question::Indicator, &within)
        .expect("the indicator was not answered");

    assert_eq!(
        network.sent()[0].body.as_deref(),
        Some(body(" user:example-org repo:example-user/notes").as_str())
    );
}

#[test]
fn a_setting_with_nothing_usable_sends_nothing_and_says_to_check_it() {
    let (_home, reviews, network) = loaded(200, include_str!("../fixtures/pulls.json"));
    let unusable = Access {
        settings: BTreeMap::from([(
            SettingKey("within".to_owned()),
            "../.. org:x\" is:closed".to_owned(),
        )]),
        ..trusted()
    };

    assert_eq!(
        reviews.ask(Question::Indicator, &unusable),
        Ok(Answer::Indicator(Some(said("Check its setting"))))
    );
    assert!(network.sent().is_empty());
}

#[test]
fn hostile_pull_requests_are_shown_plain_cut_or_left_out_and_never_link_elsewhere() {
    let long = "A very long title ".repeat(20);
    let hostile = serde_json::json!({
        "data": {
            "waiting": {
                "issueCount": 18_446_744_073_709_551_615_u64,
                "nodes": [
                    null,
                    {},
                    {
                        "number": 3,
                        "title": "Pay \u{202e}gnp.exe\u{7}\n now",
                        "updatedAt": "2026-13-02T11:00:00Z",
                        "isDraft": false,
                        "repository": { "nameWithOwner": "evil.example.com/../x" }
                    },
                    { "number": 0, "title": "No number" },
                    { "number": 4, "title": "\u{200b}" },
                    {
                        "number": 5,
                        "title": long,
                        "updatedAt": "2026-12-03T12:00:00Z",
                        "repository": { "nameWithOwner": "example-org/service" }
                    }
                ]
            },
            "yours": {
                "issueCount": 1,
                "nodes": [
                    {
                        "number": 6,
                        "title": "Unknown states",
                        "reviewDecision": "MERGED_BY_MAGIC",
                        "statusCheckRollup": { "state": "\u{202e}SUCCESS" },
                        "repository": { "nameWithOwner": "example-org/service" }
                    }
                ]
            }
        }
    })
    .to_string();
    let (_home, reviews, _network) = loaded(200, &hostile);
    reviews.keep_credential(HOST, TOKEN);

    assert_eq!(
        reviews.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("999+ to review"))))
    );
    let panel = panel(&reviews, &trusted());
    assert_eq!(
        panel.blocks[..2],
        [
            Block::Chips(vec!["Waiting for your review: 2 of 999+".to_owned()]),
            Block::Rows(vec![
                row(
                    "A very long title A very long title A very long title A very long tit...",
                    "example-org/service #5",
                    None,
                    None,
                ),
                row("Pay gnp.exe now", "#3", None, None),
            ]),
        ]
    );
    assert_eq!(
        links(&panel.blocks[2]),
        [(
            "example-org/service #5",
            "https://github.com/example-org/service/pull/5"
        )]
    );
    assert_eq!(panel.blocks[3], Block::Chips(vec!["Yours: 1".to_owned()]));
    assert_eq!(
        panel.blocks[4],
        Block::Rows(vec![row(
            "Unknown states",
            "example-org/service #6",
            None,
            None
        )])
    );
}

#[test]
fn broken_answers_are_a_plain_failure() {
    for (status, body, said_value) in [
        (200, "{\"data\": {\"waiting\": ".to_owned(), "Unreadable"),
        (200, "\u{0}\u{1}binary".to_owned(), "Unreadable"),
        (
            200,
            "{\"data\": {\"waiting\": {\"issueCount\": -1, \"nodes\": []}, \"yours\": {\"issueCount\": 0, \"nodes\": []}}}".to_owned(),
            "Unreadable",
        ),
        (200, "x".repeat(1024 * 1024 + 1), "Unreadable"),
        (500, "<html>\u{202e}</html>".to_owned(), "Unreachable"),
        (302, String::new(), "Unreachable"),
    ] {
        let (_home, reviews, _network) = loaded(status, &body);
        reviews.keep_credential(HOST, TOKEN);

        assert_eq!(
            reviews.ask(Question::Indicator, &trusted()),
            Ok(Answer::Indicator(Some(said(said_value)))),
            "status {status}"
        );
        assert_eq!(
            panel(&reviews, &trusted()).blocks[0],
            Block::Chips(vec![said_value.to_owned()])
        );
    }
}

#[test]
fn nothing_open_is_said_in_words() {
    let empty = "{\"data\": {\"waiting\": {\"issueCount\": 0, \"nodes\": []}, \"yours\": {\"issueCount\": 0, \"nodes\": []}}}";
    let (_home, reviews, _network) = loaded(200, empty);

    assert_eq!(
        reviews.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Nothing to review"))))
    );
    let panel = panel(&reviews, &trusted());
    assert_eq!(
        panel.blocks[..2],
        [
            Block::Chips(vec!["Nothing waiting for your review".to_owned()]),
            Block::Chips(vec!["None of yours open".to_owned()]),
        ]
    );
    assert_eq!(panel.blocks.len(), 3);
}

#[test]
fn a_secondary_rate_limit_stops_it_for_a_minute_and_then_for_twice_as_long() {
    let (_home, reviews, network) = loaded(403, include_str!("../fixtures/secondary.json"));
    reviews.keep_credential(HOST, TOKEN);

    assert_eq!(
        reviews.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Rate limited"))))
    );
    let limited = panel(&reviews, &trusted());
    assert_eq!(
        limited.subtitle.as_deref(),
        Some("GitHub limits its requests; it asks again in a minute")
    );
    assert_eq!(
        limited.blocks[0],
        Block::Chips(vec!["Rate limited".to_owned()])
    );
    refreshed(&reviews);
    assert_eq!(network.sent().len(), 1);

    reviews.set_time(later(61));
    reviews
        .ask(Question::Indicator, &trusted())
        .expect("the indicator was not answered");
    assert_eq!(network.sent().len(), 2);

    reviews.set_time(later(61 + 119));
    reviews
        .ask(Question::Indicator, &trusted())
        .expect("the indicator was not answered");
    assert_eq!(network.sent().len(), 2);
    assert_eq!(
        panel(&reviews, &trusted()).subtitle.as_deref(),
        Some("GitHub limits its requests; it asks again in a minute")
    );

    reviews.set_time(later(61 + 121));
    reviews
        .ask(Question::Indicator, &trusted())
        .expect("the indicator was not answered");
    assert_eq!(network.sent().len(), 3);
}

#[test]
fn an_answer_with_errors_and_no_data_is_refused_and_also_waits() {
    let (_home, reviews, network) = loaded(200, include_str!("../fixtures/limited.json"));
    reviews.keep_credential(HOST, TOKEN);

    assert_eq!(
        reviews.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Refused by GitHub"))))
    );
    reviews
        .ask(Question::Indicator, &trusted())
        .expect("the indicator was not answered");
    assert_eq!(network.sent().len(), 1);
}

#[test]
fn refresh_reads_again() {
    let (_home, reviews, network) = loaded(200, include_str!("../fixtures/pulls.json"));
    reviews.keep_credential(HOST, TOKEN);

    reviews
        .ask(Question::Indicator, &trusted())
        .expect("the indicator was not answered");
    let panel = refreshed(&reviews);

    assert_eq!(panel.blocks.len(), 7);
    assert_eq!(network.sent().len(), 2);
}

fn loaded(status: u16, body: &str) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    let home = TemporaryFolder::new("reviews");
    let network = Arc::new(Recorded::new([(
        ENDPOINT.to_owned(),
        NetworkResponse {
            status,
            body: body.to_owned(),
            headers: Default::default(),
        },
    )]));
    let reviews = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    reviews.set_time(NOON);
    (home, reviews, network)
}

fn trusted() -> Access {
    Access {
        hosts: BTreeSet::from([HOST.to_owned(), PAGES.to_owned()]),
        sends: BTreeSet::from([HOST.to_owned()]),
        sends_with_credential: BTreeSet::from([HOST.to_owned()]),
        credentials: BTreeMap::from([
            (HOST.to_owned(), CredentialKind::Bearer),
            (PAGES.to_owned(), CredentialKind::Bearer),
        ]),
        ..Access::default()
    }
}

fn later(seconds: u64) -> Moment {
    Moment {
        seconds: NOON.seconds + seconds,
        ..NOON
    }
}

fn body(qualifiers: &str) -> String {
    serde_json::json!({
        "query": QUERY,
        "variables": {
            "waiting": format!("{WAITING}{qualifiers}"),
            "yours": format!("{YOURS}{qualifiers}"),
        },
    })
    .to_string()
}

fn said(value: &str) -> Indicator {
    Indicator {
        label: "Reviews".to_owned(),
        value: value.to_owned(),
    }
}

fn row(title: &str, subtitle: &str, value: Option<&str>, status: Option<StageStatus>) -> Row {
    Row {
        title: title.to_owned(),
        subtitle: Some(subtitle.to_owned()),
        value: value.map(str::to_owned),
        status,
    }
}

fn links(block: &Block) -> Vec<(&str, &str)> {
    let Block::Links(links) = block else {
        panic!("not a block of links: {block:?}");
    };
    links
        .iter()
        .map(|Link { label, address }| (label.as_str(), address.text()))
        .collect()
}

fn panel(reviews: &LoadedPlugin, access: &Access) -> Panel {
    match reviews.ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn refreshed(reviews: &LoadedPlugin) -> Panel {
    match reviews.ask(
        Question::Command(CommandIdentifier("refresh".to_owned())),
        &trusted(),
    ) {
        Ok(Answer::Command(Some(panel))) => panel,
        other => panic!("refresh did not answer with a panel: {other:?}"),
    }
}
