use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, Credential, CredentialKind, Indicator, Link,
    LoadedPlugin, Moment, NetworkResponse, Panel, Question, Recorded, Row, SettingKey, StageStatus,
    TemporaryFolder,
};

const PACKAGE: &str = "blossom-vercel";
const HOST: &str = "api.vercel.com";
const PAGES: &str = "vercel.com";
const LISTED: &str = "https://api.vercel.com/v7/deployments?limit=10";
const TOKEN: &str = "vcp_0123456789abcdefTEST";
const NOW_SECONDS: u64 = 1_800_000_000;

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_reads_the_api_with_a_bearer_token_links_to_the_pages_and_never_sends() {
    let (_home, vercel, _network) = loaded(&[]);
    let description = vercel.description();

    assert_eq!(description.display_name, "Vercel");
    assert_eq!(description.contract_version, 2);
    assert_eq!(description.asks.hosts, BTreeSet::from([HOST.to_owned()]));
    assert_eq!(description.links, BTreeSet::from([PAGES.to_owned()]));
    assert!(description.asks.sends.is_empty());
    assert!(description.asks.sends_with_credential.is_empty());
    assert!(description.asks.paths.is_empty());
    assert!(description.folders.is_empty());
    assert_eq!(
        description.credentials,
        [Credential {
            host: HOST.to_owned(),
            kind: CredentialKind::Bearer,
        }]
    );
    assert_eq!(
        description
            .settings
            .iter()
            .map(|setting| (setting.key.0.as_str(), setting.default.as_str()))
            .collect::<Vec<_>>(),
        [("team", ""), ("deployments", "10")]
    );
}

#[test]
fn without_the_network_it_sends_nothing_and_says_so() {
    let (_home, vercel, network) = loaded(&[(LISTED, 200, deployments())]);
    vercel.keep_credential(HOST, TOKEN);

    assert_eq!(
        vercel.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(said("Needs the network"))))
    );
    let panel = panel(&vercel, &Access::default());
    assert_eq!(
        panel.blocks[0],
        Block::Chips(vec!["Needs the network".to_owned()])
    );
    assert!(links(&panel).is_empty());
    assert!(network.sent().is_empty());
}

#[test]
fn with_its_token_the_header_arrives_and_the_plugin_never_sees_it() {
    let (_home, vercel, network) = loaded(&[(LISTED, 200, deployments())]);
    vercel.keep_credential(HOST, TOKEN);
    vercel.set_time(now());

    let indicator = vercel.ask(Question::Indicator, &trusted());
    let panel = panel(&vercel, &trusted());

    assert_eq!(
        indicator,
        Ok(Answer::Indicator(Some(said(
            "1 building, 1 queued, 1 failed"
        ))))
    );
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("The latest 6 deployments, newest first")
    );
    assert_eq!(
        rows(&panel),
        [
            row(
                "website",
                Some("Production, main, 4f2a9c1"),
                "Building, just now",
                StageStatus::Working
            ),
            row(
                "dashboard",
                None,
                "Queued, 2 minutes ago",
                StageStatus::Pending
            ),
            row(
                "docs",
                Some("fix-typo, a1b2c3d"),
                "Error, 10 minutes ago",
                StageStatus::Failed
            ),
            row(
                "website",
                Some("Production, main, 0e1d2c3"),
                "Ready, 2 hours ago",
                StageStatus::Completed
            ),
            row(
                "dashboard",
                Some("preview/search, fedcba9"),
                "Canceled, 1 day ago",
                StageStatus::Skipped
            ),
            row(
                "docs",
                Some("Production, main, 13579bd"),
                "Ready, 2 days ago",
                StageStatus::Completed
            ),
        ]
    );
    assert_eq!(
        links(&panel),
        [
            (
                "Inspect website, Building",
                "https://vercel.com/example/website/1111111111111111111111111111"
            ),
            (
                "Inspect dashboard, Queued",
                "https://vercel.com/example/dashboard/2222222222222222222222222222"
            ),
            (
                "Inspect docs, Error",
                "https://vercel.com/example/docs/3333333333333333333333333333"
            ),
            (
                "Inspect website, Ready",
                "https://vercel.com/example/website/4444444444444444444444444444"
            ),
            (
                "Inspect dashboard, Canceled",
                "https://vercel.com/example/dashboard/5555555555555555555555555555"
            ),
            (
                "Inspect docs, Ready",
                "https://vercel.com/example/docs/6666666666666666666666666666"
            ),
        ]
    );
    let sent = network.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "GET");
    assert_eq!(sent[0].url, LISTED);
    assert_eq!(sent[0].body, None);
    assert_eq!(
        sent[0].headers.get("authorization").map(String::as_str),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    assert!(!format!("{indicator:?}{panel:?}").contains(TOKEN));
}

#[test]
fn without_a_token_kept_the_request_goes_without_one_and_it_asks_for_it() {
    let (_home, vercel, network) =
        loaded(&[(LISTED, 403, include_str!("../fixtures/missing.json"))]);

    assert_eq!(
        vercel.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Needs its token"))))
    );
    assert_eq!(
        panel(&vercel, &trusted()).blocks[0],
        Block::Chips(vec!["Needs its token".to_owned()])
    );
    assert!(
        network
            .sent()
            .iter()
            .all(|request| !request.headers.contains_key("authorization"))
    );
}

#[test]
fn a_token_refused_or_a_rate_limit_is_said_plainly() {
    for (status, body, said_value) in [
        (
            403,
            include_str!("../fixtures/invalid.json"),
            "Token refused",
        ),
        (401, "{}", "Token refused"),
        (403, "<html>forbidden</html>", "Token refused"),
        (
            429,
            "{\"error\":{\"code\":\"rate_limited\"}}",
            "Rate limited",
        ),
        (500, "Internal Server Error", "Answered 500"),
        (302, "", "Answered 302"),
    ] {
        let (_home, vercel, _network) = loaded(&[(LISTED, status, body)]);
        vercel.keep_credential(HOST, TOKEN);

        assert_eq!(
            vercel.ask(Question::Indicator, &trusted()),
            Ok(Answer::Indicator(Some(said(said_value)))),
            "status {status}"
        );
        assert_eq!(
            panel(&vercel, &trusted()).blocks[0],
            Block::Chips(vec![said_value.to_owned()]),
            "status {status}"
        );
    }
}

#[test]
fn a_broken_huge_or_missing_answer_is_a_plain_failure() {
    let huge = format!(
        "{{\"deployments\":[],\"padding\":\"{}\"}}",
        "x".repeat(2 * 1024 * 1024)
    );
    for (answers, said_value) in [
        (vec![(LISTED, 200, "{\"deployments\": [")], "Unreadable"),
        (vec![(LISTED, 200, "{\"deployments\": 7}")], "Unreadable"),
        (
            vec![(LISTED, 200, "{\"deployments\":[{\"name\":1}]}")],
            "Unreadable",
        ),
        (vec![(LISTED, 200, huge.as_str())], "Answer too large"),
        (Vec::new(), "Unreachable"),
    ] {
        let (_home, vercel, _network) = loaded(&answers);
        vercel.keep_credential(HOST, TOKEN);

        assert_eq!(
            vercel.ask(Question::Indicator, &trusted()),
            Ok(Answer::Indicator(Some(said(said_value))))
        );
    }
}

#[test]
fn hostile_text_is_shown_plain_and_what_does_not_fit_is_left_out() {
    let long_branch = "b".repeat(200);
    let hostile = serde_json::json!({
        "deployments": [
            {
                "name": "Pay \u{202e}gnp.exe\u{7}\n\u{1b}[31m",
                "projectId": "prj_one",
                "readyState": "READY",
                "created": NOW_SECONDS * 1000 - 90_000,
                "target": "production",
                "inspectorUrl": "https://vercel.com.evil.example/x",
                "meta": {
                    "githubCommitRef": "feat/\u{200b}hidden\u{2028}line",
                    "githubCommitSha": "not-a-commit-hash"
                }
            },
            {
                "name": "\u{200b}\u{2060}",
                "projectId": "prj_two",
                "readyState": "SOMETHING_NEW",
                "inspectorUrl": "https://vercel.com/example/../../evil",
                "meta": { "githubCommitRef": long_branch, "githubCommitSha": "abc" }
            },
            {
                "name": "later",
                "projectId": "prj_three",
                "readyState": "READY",
                "created": u64::MAX
            }
        ],
        "pagination": { "count": 3, "next": null, "prev": null }
    })
    .to_string();
    let (_home, vercel, _network) = loaded(&[(LISTED, 200, &hostile)]);
    vercel.keep_credential(HOST, TOKEN);
    vercel.set_time(now());

    assert_eq!(
        vercel.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Ready"))))
    );
    let panel = panel(&vercel, &trusted());
    assert!(links(&panel).is_empty());
    assert_eq!(
        rows(&panel),
        [
            Row {
                title: "later".to_owned(),
                subtitle: None,
                value: Some("Ready".to_owned()),
                status: Some(StageStatus::Completed),
            },
            row(
                "Pay gnp.exe [31m",
                Some("Production, feat/ hidden line"),
                "Ready, 1 minute ago",
                StageStatus::Completed
            ),
            Row {
                title: "Unnamed project".to_owned(),
                subtitle: None,
                value: Some("Unknown state".to_owned()),
                status: None,
            },
        ]
    );
}

#[test]
fn a_link_is_shown_only_to_a_plain_page_of_vercel() {
    let long = format!("https://vercel.com/{}", "a".repeat(300));
    for address in [
        "http://vercel.com/example/site/1",
        "https://vercel.com/example/site/1?token=x",
        "https://vercel.com/example/site 1",
        "https://user@vercel.com/example/site/1",
        "https://vercel.com:8443/example/site/1",
        "https://vercel.com/",
        "javascript:alert(1)",
        long.as_str(),
    ] {
        let answer = serde_json::json!({
            "deployments": [{
                "name": "site",
                "readyState": "READY",
                "inspectorUrl": address
            }]
        })
        .to_string();
        let (_home, vercel, _network) = loaded(&[(LISTED, 200, &answer)]);
        vercel.keep_credential(HOST, TOKEN);

        let panel = panel(&vercel, &trusted());
        assert_eq!(rows(&panel).len(), 1, "{address}");
        assert!(links(&panel).is_empty(), "{address}");
    }
}

#[test]
fn it_shows_the_newest_first_and_no_more_than_asked() {
    let many = serde_json::json!({
        "deployments": (0..40_u64)
            .map(|index| serde_json::json!({
                "name": format!("project-{index}"),
                "projectId": format!("prj_{index}"),
                "readyState": if index == 39 { "ERROR" } else { "READY" },
                "created": NOW_SECONDS * 1000 - 3_600_000 + index * 60_000,
            }))
            .collect::<Vec<_>>(),
        "pagination": { "count": 40, "next": null, "prev": null }
    })
    .to_string();
    let (_home, vercel, _network) = loaded(&[(LISTED, 200, &many)]);
    vercel.keep_credential(HOST, TOKEN);
    vercel.set_time(now());

    assert_eq!(
        vercel.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("1 failed"))))
    );
    let shown = rows(&panel(&vercel, &trusted()));
    assert_eq!(shown.len(), 10);
    assert_eq!(shown[0].title, "project-39");
    assert_eq!(shown[0].value.as_deref(), Some("Error, 21 minutes ago"));
    assert_eq!(shown[9].title, "project-30");
}

#[test]
fn a_failure_fixed_by_a_newer_deployment_is_not_counted() {
    let fixed = serde_json::json!({
        "deployments": [
            { "name": "site", "projectId": "prj_site", "readyState": "READY", "created": 2_000 },
            { "name": "site", "projectId": "prj_site", "readyState": "ERROR", "created": 1_000 }
        ],
        "pagination": { "count": 2, "next": null, "prev": null }
    })
    .to_string();
    let (_home, vercel, _network) = loaded(&[(LISTED, 200, &fixed)]);
    vercel.keep_credential(HOST, TOKEN);

    assert_eq!(
        vercel.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Ready"))))
    );
}

#[test]
fn no_deployment_is_said_with_a_chip() {
    let (_home, vercel, _network) = loaded(&[(
        LISTED,
        200,
        "{\"deployments\":[],\"pagination\":{\"count\":0,\"next\":null,\"prev\":null}}",
    )]);
    vercel.keep_credential(HOST, TOKEN);

    assert_eq!(
        vercel.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("No deployments"))))
    );
    assert_eq!(
        panel(&vercel, &trusted()).blocks[0],
        Block::Chips(vec!["No deployments".to_owned()])
    );
}

#[test]
fn its_settings_choose_the_team_and_how_many_and_never_another_address() {
    let empty = "{\"deployments\":[],\"pagination\":{\"count\":0,\"next\":null,\"prev\":null}}";
    for (team, count, address) in [
        (
            "team_AbC123",
            "3",
            Some("https://api.vercel.com/v7/deployments?limit=3&teamId=team_AbC123"),
        ),
        (
            " my-team ",
            "20",
            Some("https://api.vercel.com/v7/deployments?limit=20&slug=my-team"),
        ),
        ("", "500", Some(LISTED)),
        ("", "two", Some(LISTED)),
        ("", "0", Some(LISTED)),
        ("my-team&limit=100", "3", None),
        ("../v2/user", "3", None),
        ("evil.example.com/x", "3", None),
    ] {
        let answers: Vec<(&str, u16, &str)> = address
            .map(|address| vec![(address, 200, empty)])
            .unwrap_or_default();
        let (_home, vercel, network) = loaded(&answers);
        vercel.keep_credential(HOST, TOKEN);
        let chosen = Access {
            settings: BTreeMap::from([
                (SettingKey("team".to_owned()), team.to_owned()),
                (SettingKey("deployments".to_owned()), count.to_owned()),
            ]),
            ..trusted()
        };

        let expected = match address {
            Some(_) => "No deployments",
            None => "Check its team",
        };
        assert_eq!(
            vercel.ask(Question::Indicator, &chosen),
            Ok(Answer::Indicator(Some(said(expected)))),
            "team {team:?}, count {count:?}"
        );
        assert_eq!(
            network.asked(),
            address.map(str::to_owned).into_iter().collect::<Vec<_>>(),
            "team {team:?}, count {count:?}"
        );
    }
}

#[test]
fn refresh_reads_again() {
    let (_home, vercel, network) = loaded(&[(LISTED, 200, deployments())]);
    vercel.keep_credential(HOST, TOKEN);

    let _ = vercel.ask(Question::Indicator, &trusted());
    let Ok(Answer::Command(Some(panel))) = vercel.ask(
        Question::Command(CommandIdentifier("refresh".to_owned())),
        &trusted(),
    ) else {
        panic!("refresh did not answer with a panel");
    };
    assert_eq!(rows(&panel).len(), 6);
    assert_eq!(network.sent().len(), 2);
}

fn deployments() -> &'static str {
    include_str!("../fixtures/deployments.json")
}

fn loaded(answers: &[(&str, u16, &str)]) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    let home = TemporaryFolder::new("vercel");
    let network = Arc::new(Recorded::new(answers.iter().map(
        |(address, status, body)| {
            (
                (*address).to_owned(),
                NetworkResponse {
                    status: *status,
                    body: (*body).to_owned(),
                    headers: Default::default(),
                },
            )
        },
    )));
    let vercel = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    (home, vercel, network)
}

fn trusted() -> Access {
    Access {
        hosts: BTreeSet::from([HOST.to_owned()]),
        credentials: BTreeMap::from([(HOST.to_owned(), CredentialKind::Bearer)]),
        ..Access::default()
    }
}

fn now() -> Moment {
    Moment {
        seconds: NOW_SECONDS,
        offset_seconds: 0,
    }
}

fn said(value: &str) -> Indicator {
    Indicator {
        label: "Vercel".to_owned(),
        value: value.to_owned(),
    }
}

fn row(title: &str, subtitle: Option<&str>, value: &str, status: StageStatus) -> Row {
    Row {
        title: title.to_owned(),
        subtitle: subtitle.map(str::to_owned),
        value: Some(value.to_owned()),
        status: Some(status),
    }
}

fn panel(vercel: &LoadedPlugin, access: &Access) -> Panel {
    match vercel.ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn rows(panel: &Panel) -> Vec<Row> {
    let Block::Rows(rows) = &panel.blocks[0] else {
        panic!("the panel has no rows: {panel:?}");
    };
    rows.clone()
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
