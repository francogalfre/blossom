use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, Credential, CredentialKind, Indicator, LoadedPlugin,
    NetworkResponse, Panel, Question, Recorded, Row, TemporaryFolder,
};

const PACKAGE: &str = "blossom-linear";
const HOST: &str = "api.linear.app";
const ENDPOINT: &str = "https://api.linear.app/graphql";
const TOKEN: &str = "lin_api_0123456789abcdefTEST";
const QUERY: &str = "query { viewer { assignedIssues(first: 50, filter: { state: { type: { nin: [\"completed\", \"canceled\"] } } }) { nodes { identifier title } pageInfo { hasNextPage } } } }";

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_reads_one_host_sends_to_it_and_keeps_a_token_for_it_that_needs_its_own_grant_to_post() {
    let (_home, linear, _network) = loaded(200, include_str!("../fixtures/assigned.json"));
    let description = linear.description();

    assert_eq!(description.display_name, "Linear");
    assert_eq!(description.asks.hosts, BTreeSet::from([HOST.to_owned()]));
    assert_eq!(description.asks.sends, BTreeSet::from([HOST.to_owned()]));
    assert_eq!(
        description.asks.sends_with_credential,
        BTreeSet::from([HOST.to_owned()])
    );
    assert_eq!(
        description.credentials,
        [Credential {
            host: HOST.to_owned(),
            kind: CredentialKind::Authorization,
        }]
    );
    assert!(description.asks.paths.is_empty());
}

#[test]
fn without_the_network_it_sends_nothing_and_says_so() {
    let (_home, linear, network) = loaded(200, include_str!("../fixtures/assigned.json"));
    linear.keep_credential(HOST, TOKEN);

    assert_eq!(
        linear.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(said("Needs the network"))))
    );
    assert!(network.sent().is_empty());
}

#[test]
fn with_its_token_and_the_grant_to_send_with_it_the_header_arrives_and_the_plugin_never_sees_it() {
    let (_home, linear, network) = loaded(200, include_str!("../fixtures/assigned.json"));
    linear.keep_credential(HOST, TOKEN);

    let indicator = linear.ask(Question::Indicator, &trusted());
    let panel = panel(&linear, &trusted());

    assert_eq!(indicator, Ok(Answer::Indicator(Some(said("2")))));
    assert_eq!(
        rows(&panel),
        [
            ("Show the plugins in peek", "ENG-412"),
            ("Keep tokens in the Keychain", "ENG-415"),
        ]
    );
    let sent = network.sent();
    assert_eq!(sent.len(), 1);
    for request in &sent {
        assert_eq!(request.method, "POST");
        assert_eq!(request.url, ENDPOINT);
        assert_eq!(request.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            request.body.as_deref(),
            Some(serde_json::json!({ "query": QUERY }).to_string().as_str())
        );
        assert_eq!(
            request.headers.get("authorization").map(String::as_str),
            Some(TOKEN)
        );
    }
    assert!(!format!("{indicator:?}{panel:?}").contains(TOKEN));
}

#[test]
fn without_the_grant_to_send_with_its_token_the_post_goes_without_it_and_it_asks_for_it() {
    let (_home, linear, network) = loaded(400, include_str!("../fixtures/unauthenticated.json"));
    linear.keep_credential(HOST, TOKEN);
    let untrusted = Access {
        sends_with_credential: BTreeSet::new(),
        ..trusted()
    };

    assert_eq!(
        linear.ask(Question::Indicator, &untrusted),
        Ok(Answer::Indicator(Some(said("Needs its token"))))
    );
    let panel = panel(&linear, &untrusted);
    assert_eq!(
        panel.blocks[0],
        Block::Chips(vec!["Needs its token".to_owned()])
    );
    let sent = network.sent();
    assert_eq!(sent.len(), 1);
    assert!(
        sent.iter()
            .all(|request| !request.headers.contains_key("authorization"))
    );
}

#[test]
fn without_a_token_kept_the_post_goes_without_one_and_it_asks_for_it() {
    let (_home, linear, network) = loaded(400, include_str!("../fixtures/unauthenticated.json"));

    assert_eq!(
        linear.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("Needs its token"))))
    );
    assert!(
        network
            .sent()
            .iter()
            .all(|request| !request.headers.contains_key("authorization"))
    );
}

#[test]
fn a_hostile_title_is_shown_plain_and_a_long_list_is_counted_with_a_plus() {
    let hostile = serde_json::json!({
        "data": { "viewer": { "assignedIssues": {
            "nodes": [
                { "identifier": "ENG-1", "title": "Pay \u{202e}gnp.exe\u{7}" },
                { "identifier": "\u{200b}", "title": "No identifier" }
            ],
            "pageInfo": { "hasNextPage": true }
        } } }
    })
    .to_string();
    let (_home, linear, _network) = loaded(200, &hostile);
    linear.keep_credential(HOST, TOKEN);

    assert_eq!(
        linear.ask(Question::Indicator, &trusted()),
        Ok(Answer::Indicator(Some(said("1+"))))
    );
    let panel = panel(&linear, &trusted());
    assert_eq!(rows(&panel), [("Pay gnp.exe", "ENG-1")]);
}

#[test]
fn refresh_reads_again() {
    let (_home, linear, network) = loaded(200, include_str!("../fixtures/assigned.json"));
    linear.keep_credential(HOST, TOKEN);

    let Ok(Answer::Command(Some(panel))) = linear.ask(
        Question::Command(CommandIdentifier("refresh".to_owned())),
        &trusted(),
    ) else {
        panic!("refresh did not answer with a panel");
    };
    assert_eq!(rows(&panel).len(), 2);
    assert_eq!(network.sent().len(), 1);
}

fn loaded(status: u16, body: &str) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    let home = TemporaryFolder::new("linear");
    let network = Arc::new(Recorded::new([(
        ENDPOINT.to_owned(),
        NetworkResponse {
            status,
            body: body.to_owned(),
            headers: Default::default(),
        },
    )]));
    let linear = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    (home, linear, network)
}

fn trusted() -> Access {
    Access {
        hosts: BTreeSet::from([HOST.to_owned()]),
        sends: BTreeSet::from([HOST.to_owned()]),
        sends_with_credential: BTreeSet::from([HOST.to_owned()]),
        credentials: BTreeMap::from([(HOST.to_owned(), CredentialKind::Authorization)]),
        ..Access::default()
    }
}

fn said(value: &str) -> Indicator {
    Indicator {
        label: "Linear".to_owned(),
        value: value.to_owned(),
    }
}

fn panel(linear: &LoadedPlugin, access: &Access) -> Panel {
    match linear.ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn rows(panel: &Panel) -> Vec<(&str, &str)> {
    let Block::Rows(rows) = &panel.blocks[0] else {
        panic!("the panel has no rows: {panel:?}");
    };
    rows.iter()
        .map(|Row { title, value, .. }| (title.as_str(), value.as_deref().unwrap_or_default()))
        .collect()
}
