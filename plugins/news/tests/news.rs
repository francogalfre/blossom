use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, Indicator, LoadedPlugin, NetworkResponse, Panel,
    Question, Recorded, Row, TemporaryFolder,
};

const PACKAGE: &str = "blossom-news";
const HOST: &str = "hacker-news.firebaseio.com";
const TOP: &str = "https://hacker-news.firebaseio.com/v0/topstories.json";
const FIRST: &str = "https://hacker-news.firebaseio.com/v0/item/50712373.json";
const SECOND: &str = "https://hacker-news.firebaseio.com/v0/item/50707834.json";
const THIRD: &str = "https://hacker-news.firebaseio.com/v0/item/50707866.json";
const FOURTH: &str = "https://hacker-news.firebaseio.com/v0/item/50713737.json";
const FIFTH: &str = "https://hacker-news.firebaseio.com/v0/item/50713581.json";
const HOSTILE_TOP: &str = "[1, 2, 3, 4, 5, 6]";
const NOT_READ: &str = "A story not read yet";
const UNREADABLE: &str = "A story that could not be read";
const LARGE_BODY_SIZE: usize = 2 * 1024 * 1024;
const NEARLY_LARGE_BODY_SIZE: usize = 1000 * 1000;
const HANGING: Duration = Duration::from_secs(5);

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_for_exactly_the_api_of_hacker_news_and_nothing_else() {
    let (_home, news, _network) = loaded(&[]);
    let description = news.description();

    assert_eq!(description.display_name, "News");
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
    let (_home, news, network) = loaded(&recorded());

    assert_eq!(
        news.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(said("Needs the network"))))
    );
    let panel = panel(&news, &Access::default());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Turn on its network in Settings to read")
    );
    assert_eq!(chips(&panel), ["Needs the network"]);
    assert!(network.asked().is_empty());
}

#[test]
fn each_look_reads_the_front_page_and_two_stories_and_the_top_headline_first() {
    let (_home, news, network) = loaded(&recorded());

    assert_eq!(
        news.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Bob's Company"))))
    );
    assert_eq!(network.asked(), [TOP, FIRST, SECOND]);
}

#[test]
fn the_panel_fills_in_over_looks_and_then_reads_again_those_read_longest_ago() {
    let (_home, news, network) = loaded(&recorded());
    let bob = ("Bob's Company", "168 points");
    let lattice = (
        "Initial Assessment of Anthropic's Findings on Lattice Cryptography",
        "695 points",
    );
    let discs = (
        "Best Buy Putting 4K UHD Discs Back on Store Shelves",
        "481 points",
    );
    let baggins = ("Baggins End", "8 points");
    let polishing = (
        "Show HN: A GUI for polishing the text your coding agent writes",
        "13 points",
    );
    let not_read = (NOT_READ, "");

    let first = panel(&news, &granted());
    assert_eq!(
        first.subtitle.as_deref(),
        Some("The front page of Hacker News")
    );
    assert_eq!(rows(&first), [bob, lattice, not_read, not_read, not_read]);
    let refreshed = news.ask(
        Question::Command(CommandIdentifier("refresh".to_owned())),
        &granted(),
    );
    let Ok(Answer::Command(Some(second))) = refreshed else {
        panic!("refresh did not answer with the panel: {refreshed:?}");
    };
    assert_eq!(rows(&second), [bob, lattice, discs, baggins, not_read]);
    let third = panel(&news, &granted());
    assert_eq!(rows(&third), [bob, lattice, discs, baggins, polishing]);
    panel(&news, &granted());
    assert_eq!(
        network.asked(),
        [
            TOP, FIRST, SECOND, TOP, THIRD, FOURTH, TOP, FIFTH, FIRST, TOP, SECOND, THIRD
        ]
    );
}

#[test]
fn hostile_headlines_are_shown_plain_and_cut_and_never_fail_the_answer() {
    let long = format!(r#"{{"title":"{}","score":1}}"#, "L".repeat(5000));
    let (_home, news, _network) = loaded(&[
        (TOP, 200, HOSTILE_TOP),
        (
            &item(1),
            200,
            r#"{"title":"\u202eevil\u0007\u200b \u001b[31mred \u2066hidden\u2069 \ud83d\ude00 cafe\u0301","score":42}"#,
        ),
        (&item(2), 200, &long),
        (&item(3), 200, r#"{"title":"","score":9}"#),
        (&item(4), 200, r#"{"title":"\u200b\u2028\u00ad","score":9}"#),
        (
            &item(5),
            200,
            r#"{"title":"Flagged","score":3,"dead":true}"#,
        ),
    ]);
    let (_other_home, other, _other_network) = loaded(&[
        (TOP, 200, HOSTILE_TOP),
        (&item(1), 200, &long),
        (&item(2), 200, r#"{"title":"Removed","deleted":true}"#),
    ]);

    assert_eq!(
        news.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("evil [31mred hidden cafe"))))
    );
    panel(&news, &granted());
    assert_eq!(
        rows(&panel(&news, &granted())),
        [
            ("evil [31mred hidden cafe", "42 points"),
            (&*"L".repeat(128), "1 point"),
            (UNREADABLE, ""),
            (UNREADABLE, ""),
            (UNREADABLE, ""),
        ]
    );
    assert_eq!(
        other.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said(&"L".repeat(32)))))
    );
    assert_eq!(rows(&panel(&other, &granted()))[1], (UNREADABLE, ""));
}

#[test]
fn a_front_page_or_a_story_that_is_broken_huge_missing_or_down_leaves_it_answering() {
    let huge = format!("[{}]", vec!["1"; LARGE_BODY_SIZE / 2].join(","));
    let cases: [(&str, u16, &str, &str); 7] = [
        ("broken", 200, "[1, 2,", "Unreadable"),
        ("strings", 200, r#"["1", "2"]"#, "Unreadable"),
        ("negative", 200, "[-1]", "Unreadable"),
        ("fractional", 200, "[1.5]", "Unreadable"),
        ("huge", 200, &huge, "Unreadable"),
        ("down", 503, "<html>down</html>", "Unreachable"),
        ("empty", 200, "[]", "No stories"),
    ];
    for (case, status, body, value) in cases {
        let (_home, news, _network) = loaded(&[(TOP, status, body)]);
        assert_eq!(
            news.ask(Question::Indicator, &granted()),
            Ok(Answer::Indicator(Some(said(value)))),
            "{case}"
        );
    }

    let (_home, news, network) = loaded(&[
        (TOP, 200, HOSTILE_TOP),
        (&item(1), 200, "null"),
        (&item(2), 200, r#"{"title": 7}"#),
        (&item(3), 404, "{}"),
        (
            &item(4),
            200,
            &format!(r#"{{"title":"{}"}}"#, "x".repeat(LARGE_BODY_SIZE)),
        ),
    ]);
    assert_eq!(
        news.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("No readable headline"))))
    );
    panel(&news, &granted());
    assert_eq!(
        rows(&panel(&news, &granted())),
        [
            (UNREADABLE, ""),
            (UNREADABLE, ""),
            (UNREADABLE, ""),
            (UNREADABLE, ""),
            (NOT_READ, ""),
        ]
    );
    assert_eq!(
        network.asked(),
        [
            TOP.to_owned(),
            item(1),
            item(2),
            TOP.to_owned(),
            item(3),
            item(4),
            TOP.to_owned(),
            item(5),
            item(1),
        ]
    );
}

#[test]
fn titles_near_the_size_of_an_answer_are_read_within_the_memory_of_a_call() {
    let spaced = format!(
        r#"{{"title":"{}","score":1}}"#,
        "a ".repeat(NEARLY_LARGE_BODY_SIZE / 2)
    );
    let (_home, news, _network) = loaded(&[
        (TOP, 200, HOSTILE_TOP),
        (&item(1), 200, &spaced),
        (&item(2), 200, &spaced),
    ]);

    for _ in 0..3 {
        assert_eq!(
            news.ask(Question::Indicator, &granted()),
            Ok(Answer::Indicator(Some(said(&vec!["a"; 16].join(" ")))))
        );
    }
}

#[test]
fn a_server_that_hangs_costs_its_request_and_the_plugin_still_answers_in_time() {
    let (_home, news, network) = slowed(&recorded(), HANGING);

    assert_eq!(
        news.ask(Question::Indicator, &granted()),
        Ok(Answer::Indicator(Some(said("Unreachable"))))
    );
    assert_eq!(network.asked(), [TOP]);
}

fn loaded(answers: &[(&str, u16, &str)]) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    slowed(answers, Duration::ZERO)
}

fn slowed(
    answers: &[(&str, u16, &str)],
    wait: Duration,
) -> (TemporaryFolder, LoadedPlugin, Arc<Recorded>) {
    let home = TemporaryFolder::new("news");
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
    let news = LoadedPlugin::start(PACKAGE, home.path(), Arc::clone(&network));
    (home, news, network)
}

fn recorded() -> [(&'static str, u16, &'static str); 6] {
    [
        (TOP, 200, include_str!("../fixtures/top.json")),
        (FIRST, 200, include_str!("../fixtures/first.json")),
        (SECOND, 200, include_str!("../fixtures/second.json")),
        (THIRD, 200, include_str!("../fixtures/third.json")),
        (FOURTH, 200, include_str!("../fixtures/fourth.json")),
        (FIFTH, 200, include_str!("../fixtures/fifth.json")),
    ]
}

fn item(identifier: u64) -> String {
    format!("https://hacker-news.firebaseio.com/v0/item/{identifier}.json")
}

fn granted() -> Access {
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

fn said(value: &str) -> Indicator {
    Indicator {
        label: "News".to_owned(),
        value: value.to_owned(),
    }
}

fn panel(news: &LoadedPlugin, access: &Access) -> Panel {
    match news.ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn rows(panel: &Panel) -> Vec<(&str, &str)> {
    let [Block::Rows(rows), Block::Buttons(_)] = panel.blocks.as_slice() else {
        panic!("the panel has no rows and button: {panel:?}");
    };
    rows.iter()
        .map(|Row { title, value, .. }| (title.as_str(), value.as_deref().unwrap_or_default()))
        .collect()
}

fn chips(panel: &Panel) -> Vec<&str> {
    let [Block::Chips(chips), Block::Buttons(_)] = panel.blocks.as_slice() else {
        panic!("the panel has no chips and button: {panel:?}");
    };
    chips.iter().map(String::as_str).collect()
}
