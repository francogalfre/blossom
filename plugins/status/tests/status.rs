use std::collections::BTreeSet;
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, Indicator, LoadedPlugin, NetworkResponse, Question,
    Recorded, StageStatus, TemporaryFolder,
};

const PACKAGE: &str = "blossom-status";
const GITHUB: &str = "https://www.githubstatus.com/api/v2/status.json";
const CLAUDE: &str = "https://status.claude.com/api/v2/status.json";
const OPENAI: &str = "https://status.openai.com/api/v2/status.json";
const HOSTS: [&str; 3] = [
    "www.githubstatus.com",
    "status.claude.com",
    "status.openai.com",
];
const LARGE_BODY_SIZE: usize = 2 * 1024 * 1024;

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_for_exactly_the_three_status_pages_and_nothing_else() {
    let (_home, status, _network) = loaded(&[]);
    let description = status.description();

    assert_eq!(description.display_name, "Status");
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
    let (_home, status, network) = loaded(&recorded_pages());

    assert_eq!(
        status.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(said("Needs the network"))))
    );
    let Ok(Answer::Panel(panel)) = status.ask(Question::Panel, &Access::default()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Turn on its network in Settings to check")
    );
    assert_eq!(values(&panel.blocks), ["Not checked"; 3]);
    assert_eq!(statuses(&panel.blocks), [None; 3]);
    assert!(links(&panel.blocks).is_empty());
    assert!(network.asked().is_empty());
}

#[test]
fn with_the_network_it_reads_each_page_once_and_says_all_is_well() {
    let (_home, status, network) = loaded(&recorded_pages());

    assert_eq!(
        status.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("All operational"))))
    );
    let Ok(Answer::Panel(panel)) = status.ask(Question::Panel, &granted()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(values(&panel.blocks), ["Operational"; 3]);
    assert_eq!(titles(&panel.blocks), ["GitHub", "Claude", "OpenAI"]);
    assert_eq!(statuses(&panel.blocks), [Some(StageStatus::Completed); 3]);
    assert_eq!(
        links(&panel.blocks),
        [
            (
                "The status page of GitHub".to_owned(),
                "https://www.githubstatus.com".to_owned()
            ),
            (
                "The status page of Claude".to_owned(),
                "https://status.claude.com".to_owned()
            ),
            (
                "The status page of OpenAI".to_owned(),
                "https://status.openai.com".to_owned()
            ),
        ]
    );
    assert_eq!(network.asked(), [GITHUB, CLAUDE, OPENAI]);
}

#[test]
fn maintenance_and_an_indicator_it_does_not_know_are_said_apart_from_incidents() {
    let maintenance = r#"{"status":{"indicator":"maintenance","description":"Under Maintenance"}}"#;
    let unknown = r#"{"status":{"indicator":"meteor","description":"Something new"}}"#;
    let (_home, status, _network) = loaded(&[
        (GITHUB, 200, maintenance),
        (CLAUDE, 200, include_str!("../fixtures/claude.json")),
        (OPENAI, 200, include_str!("../fixtures/openai.json")),
    ]);
    let (_other_home, other, _other_network) = loaded(&[
        (GITHUB, 200, maintenance),
        (CLAUDE, 200, unknown),
        (OPENAI, 200, include_str!("../fixtures/openai.json")),
    ]);

    assert_eq!(
        status.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("1 in maintenance"))))
    );
    assert_eq!(
        other.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("1 unknown"))))
    );
    let Ok(Answer::Panel(panel)) = other.ask(Question::Panel, &granted()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(
        values(&panel.blocks),
        ["Maintenance", "Unknown state", "Operational"]
    );
    assert_eq!(
        statuses(&panel.blocks),
        [None, None, Some(StageStatus::Completed)]
    );
}

#[test]
fn it_counts_the_services_with_an_incident_and_never_repeats_their_words() {
    let (_home, status, _network) = loaded(&[
        (GITHUB, 200, include_str!("../fixtures/incident.json")),
        (CLAUDE, 200, include_str!("../fixtures/claude.json")),
        (OPENAI, 200, include_str!("../fixtures/outage.json")),
    ]);

    assert_eq!(
        status.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("2 with incidents"))))
    );
    let Ok(Answer::Panel(panel)) = status.ask(Question::Panel, &granted()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(
        values(&panel.blocks),
        ["Degraded", "Operational", "Partial outage"]
    );
    assert_eq!(
        statuses(&panel.blocks),
        [
            Some(StageStatus::Failed),
            Some(StageStatus::Completed),
            Some(StageStatus::Failed)
        ]
    );
}

#[test]
fn a_page_that_is_broken_huge_or_down_is_unknown_and_the_plugin_still_answers() {
    let huge = "x".repeat(LARGE_BODY_SIZE);
    let (_home, status, _network) = loaded(&[
        (GITHUB, 200, "{\"status\": {\"indicator\": "),
        (CLAUDE, 200, &huge),
        (OPENAI, 503, "<html>down</html>"),
    ]);

    assert_eq!(
        status.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("3 unknown"))))
    );
    let Ok(Answer::Panel(panel)) = status.ask(Question::Panel, &granted()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(
        values(&panel.blocks),
        ["Unreadable", "Unreachable", "Unreachable"]
    );
}

#[test]
fn refresh_reads_the_pages_again_and_answers_with_the_panel() {
    let (_home, status, network) = loaded(&recorded_pages());
    status.ask(Question::Panel, &granted()).unwrap();

    let refreshed = status.ask(
        Question::Command(CommandIdentifier("refresh".to_owned())),
        &granted(),
    );

    let Ok(Answer::Command(Some(panel))) = refreshed else {
        panic!("refresh did not answer with the panel");
    };
    assert_eq!(values(&panel.blocks), ["Operational"; 3]);
    assert_eq!(network.asked().len(), 6);
}

fn loaded(pages: &[(&str, u16, &str)]) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    let home = TemporaryFolder::new("status");
    let network = Arc::new(Recorded::new(pages.iter().map(|(url, status, body)| {
        (
            (*url).to_owned(),
            NetworkResponse {
                status: *status,
                body: (*body).to_owned(),
                headers: Default::default(),
            },
        )
    })));
    let status = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    (home, status, network)
}

fn recorded_pages() -> [(&'static str, u16, &'static str); 3] {
    [
        (GITHUB, 200, include_str!("../fixtures/github.json")),
        (CLAUDE, 200, include_str!("../fixtures/claude.json")),
        (OPENAI, 200, include_str!("../fixtures/openai.json")),
    ]
}

fn granted() -> Access {
    Access {
        hosts: HOSTS.into_iter().map(str::to_owned).collect(),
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
        label: "Status".to_owned(),
        value: value.to_owned(),
    }
}

fn values(blocks: &[Block]) -> Vec<String> {
    rows(blocks)
        .map(|row| row.value.clone().unwrap_or_default())
        .collect()
}

fn statuses(blocks: &[Block]) -> Vec<Option<StageStatus>> {
    rows(blocks).map(|row| row.status).collect()
}

fn links(blocks: &[Block]) -> Vec<(String, String)> {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::Links(links) => links.as_slice(),
            _ => &[],
        })
        .map(|link| (link.label.clone(), link.address.text().to_owned()))
        .collect()
}

fn titles(blocks: &[Block]) -> Vec<String> {
    rows(blocks).map(|row| row.title.clone()).collect()
}

fn rows(blocks: &[Block]) -> impl Iterator<Item = &blossom_harness::Row> {
    blocks.iter().flat_map(|block| match block {
        Block::Rows(rows) => rows.as_slice(),
        _ => &[],
    })
}
