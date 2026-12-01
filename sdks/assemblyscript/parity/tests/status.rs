use std::collections::BTreeSet;

use blossom_harness::{Access, CommandIdentifier, Question, TemporaryFolder};
use blossom_parity::Pair;

const GITHUB: &str = "https://www.githubstatus.com/api/v2/status.json";
const CLAUDE: &str = "https://status.claude.com/api/v2/status.json";
const OPENAI: &str = "https://status.openai.com/api/v2/status.json";
const HOSTS: [&str; 3] = [
    "www.githubstatus.com",
    "status.claude.com",
    "status.openai.com",
];
const LARGE_BODY_SIZE: usize = 2 * 1024 * 1024;
const GITHUB_PAGE: &str = include_str!("../../../../plugins/status/fixtures/github.json");
const CLAUDE_PAGE: &str = include_str!("../../../../plugins/status/fixtures/claude.json");
const OPENAI_PAGE: &str = include_str!("../../../../plugins/status/fixtures/openai.json");
const INCIDENT_PAGE: &str = include_str!("../../../../plugins/status/fixtures/incident.json");
const OUTAGE_PAGE: &str = include_str!("../../../../plugins/status/fixtures/outage.json");

#[test]
fn both_answer_the_same_without_the_network() {
    let pair = paired(&[(GITHUB, 200, GITHUB_PAGE)]);

    asked_everything(&pair, &Access::default());
    assert!(pair.sent().is_empty());
}

#[test]
fn both_answer_the_same_on_the_recorded_pages() {
    let pair = paired(&[
        (GITHUB, 200, GITHUB_PAGE),
        (CLAUDE, 200, CLAUDE_PAGE),
        (OPENAI, 200, OPENAI_PAGE),
    ]);

    asked_everything(&pair, &granted());
    assert_eq!(pair.sent().len(), 6);
}

#[test]
fn both_answer_the_same_on_maintenance_unknown_incidents_and_outages() {
    let maintenance = r#"{"status":{"indicator":"maintenance","description":"Under Maintenance"}}"#;
    let unknown = r#"{"status":{"indicator":"meteor","description":"Something new"}}"#;
    for pages in [
        [
            (GITHUB, 200, maintenance),
            (CLAUDE, 200, CLAUDE_PAGE),
            (OPENAI, 200, OPENAI_PAGE),
        ],
        [
            (GITHUB, 200, maintenance),
            (CLAUDE, 200, unknown),
            (OPENAI, 200, OPENAI_PAGE),
        ],
        [
            (GITHUB, 200, INCIDENT_PAGE),
            (CLAUDE, 200, CLAUDE_PAGE),
            (OPENAI, 200, OUTAGE_PAGE),
        ],
    ] {
        asked_everything(&paired(&pages), &granted());
    }
}

#[test]
fn both_answer_the_same_on_pages_that_are_broken_huge_down_or_hostile() {
    let huge = "x".repeat(LARGE_BODY_SIZE);
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    let nested = format!(
        r#"{{"status":{}{{"indicator":"none"}}{}}}"#,
        "[".repeat(126),
        "]".repeat(126)
    );
    let hostile = [
        "{\"status\": {\"indicator\": ",
        huge.as_str(),
        "<html>down</html>",
        deep.as_str(),
        nested.as_str(),
        "{\"status\":{\"indicator\":\"\\u202enone\\u0000\"}}",
        r#"{"status":{"indicator":"\ud800"}}"#,
        r#"{"status":{"indicator":"\ud83c\udf38"}}"#,
        r#"{"status":{"indicator":42}}"#,
        r#"{"status":{"indicator":"none"}} trailing"#,
        r#"{"status":{"indicator":"none","indicators":[1,2.5e3,-0,true,null,{}]}}"#,
        "{\"status\":{\"indicator\":\"no\nne\"}}",
        "  {\"status\" : { \"indicator\" : \"minor\" } }  ",
        r#"{"status":{"indicator":"none"},}"#,
        r#"{"status":{"indicator":01}}"#,
    ];
    for body in hostile {
        let pair = paired(&[
            (GITHUB, 200, body),
            (CLAUDE, 503, body),
            (OPENAI, 200, OPENAI_PAGE),
        ]);
        asked_everything(&pair, &granted());
    }
}

fn paired(pages: &[(&str, u16, &str)]) -> Pair {
    let home = TemporaryFolder::new("parity-status");
    Pair::start(
        "blossom-status",
        "@blossom/assemblyscript-status",
        home.path(),
        pages,
    )
}

fn asked_everything(pair: &Pair, access: &Access) {
    pair.ask(Question::Indicator, access);
    pair.ask(Question::Panel, access);
    for command in ["refresh", "other"] {
        pair.ask(
            Question::Command(CommandIdentifier(command.to_owned())),
            access,
        );
    }
    pair.ask(Question::Panel, access);
}

fn granted() -> Access {
    Access {
        hosts: HOSTS.into_iter().map(str::to_owned).collect(),
        paths: BTreeSet::new(),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
    }
}
