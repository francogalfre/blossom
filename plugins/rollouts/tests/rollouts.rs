use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, LoadedPlugin, Moment, Panel, Progress, Question,
    Recorded, Row, TemporaryFolder,
};

const PACKAGE: &str = "blossom-rollouts";
const PATHS: [&str; 2] = ["~/.codex/sessions", "~/.codex/archived_sessions"];
const NOON_OF_THE_FIRST_OF_DECEMBER: u64 = 1_796_126_400;
const SECONDS_IN_A_DAY: u64 = 86_400;
const CURRENT: &str = ".codex/sessions/2026/12/01/rollout-2026-12-01T09-00-00-0199aaaa-0000-7000-8000-000000000001.jsonl";
const FORMER: &str = ".codex/archived_sessions/rollout-2026-12-01T08-00-00-0199bbbb-0000-7000-8000-000000000002.jsonl";

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        fs::create_dir_all(folder.path().join("home")).unwrap();
        Self { folder }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    fn log(self, path: &str, content: &[u8], modified: u64) -> Self {
        let file = self.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, content).unwrap();
        File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(modified))
            .unwrap();
        self
    }
}

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_only_for_the_logs_of_codex_and_says_what_it_needs() {
    let home = Home::new("rollouts-describe");
    let rollouts = loaded(&home.path(), NOON_OF_THE_FIRST_OF_DECEMBER);
    let description = rollouts.description();

    assert_eq!(description.display_name, "Codex usage");
    assert_eq!(description.asks, granted());
    assert_eq!(
        description
            .folders
            .iter()
            .map(|folder| (folder.name.0.as_str(), folder.title.as_str()))
            .collect::<Vec<_>>(),
        [("sessions", "Sessions folder of Codex")]
    );
    assert_eq!(
        description
            .contributions
            .commands
            .iter()
            .map(|command| command.identifier.0.as_str())
            .collect::<Vec<_>>(),
        ["today", "week", "month"]
    );
    assert_eq!(indicator(&rollouts, &Access::default()), "Not granted");
    assert_eq!(indicator(&rollouts, &granted()), "No logs");
}

#[test]
fn it_counts_each_response_once_prices_it_and_reads_the_newest_limits() {
    let home = Home::new("rollouts-counted")
        .log(
            CURRENT,
            include_bytes!("../fixtures/current.jsonl"),
            NOON_OF_THE_FIRST_OF_DECEMBER,
        )
        .log(
            FORMER,
            include_bytes!("../fixtures/former.jsonl"),
            NOON_OF_THE_FIRST_OF_DECEMBER - 3600,
        );
    let rollouts = loaded(&home.path(), NOON_OF_THE_FIRST_OF_DECEMBER);

    assert_eq!(
        indicator(&rollouts, &granted()),
        "185.6k today, 42% of 5 hours"
    );
    let panel = answered(&rollouts, Question::Panel);
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Codex today, 1 December 2026")
    );
    let [
        Block::Rows(header),
        Block::Meters(limits),
        Block::Rows(summary),
        Block::Rows(models),
        Block::Meters(projects),
        Block::Chips(chips),
        Block::Buttons(_),
    ] = panel.blocks.as_slice()
    else {
        panic!(
            "the panel is not limits, a summary, models, projects, chips and buttons: {panel:?}"
        );
    };
    assert_eq!(
        header[0].subtitle.as_deref(),
        Some("As Codex last read them, at 09:00")
    );
    assert_eq!(
        limits
            .iter()
            .map(|meter| (
                meter.label.as_str(),
                meter.value.as_deref().unwrap_or_default(),
                meter.progress
            ))
            .collect::<Vec<_>>(),
        [
            (
                "5 hours limit",
                "42% used, resets 13:30",
                Some(Progress::new(42, 100).unwrap())
            ),
            (
                "7 days limit",
                "13% used, resets 5 December 00:00",
                Some(Progress::new(13, 100).unwrap())
            ),
        ]
    );
    assert_eq!(
        rows(summary),
        [
            ("Tokens", "185.6k".to_owned()),
            ("At list prices", "\u{2265} $0.24".to_owned()),
            ("Saved by the cache", "\u{2265} $0.22".to_owned()),
        ]
    );
    assert_eq!(
        summary[1].subtitle.as_deref(),
        Some("OpenAI prices of 2 December 2026; an estimate, not a bill")
    );
    assert_eq!(
        rows(models),
        [
            ("gpt-5.4", "$0.24".to_owned()),
            ("gpt-5.1-codex", "No price".to_owned())
        ]
    );
    assert_eq!(
        projects
            .iter()
            .map(|meter| (
                meter.label.as_str(),
                meter.value.as_deref().unwrap_or_default()
            ))
            .collect::<Vec<_>>(),
        [("notch", "173.0k"), ("blossom", "12.6k")]
    );
    assert_eq!(
        chips,
        &[
            "Input 78.0k",
            "Output 3.6k",
            "Cache written 0",
            "Cache read 104.0k"
        ]
    );
}

#[test]
fn a_compressed_log_of_the_month_makes_the_month_read_in_part() {
    let twentieth = NOON_OF_THE_FIRST_OF_DECEMBER + 19 * SECONDS_IN_A_DAY;
    let home = Home::new("rollouts-compressed")
        .log(
            CURRENT,
            include_bytes!("../fixtures/current.jsonl"),
            NOON_OF_THE_FIRST_OF_DECEMBER,
        )
        .log(
            ".codex/sessions/2026/12/10/rollout-2026-12-10T09-00-00-0199dddd-0000-7000-8000-000000000004.jsonl.zst",
            &[0x28, 0xb5, 0x2f, 0xfd],
            NOON_OF_THE_FIRST_OF_DECEMBER + 9 * SECONDS_IN_A_DAY,
        );
    let rollouts = loaded(&home.path(), twentieth);

    assert_eq!(indicator(&rollouts, &granted()), "0 today");
    let month = answered(
        &rollouts,
        Question::Command(CommandIdentifier("month".to_owned())),
    );
    let [
        Block::Rows(_),
        Block::Meters(limits),
        Block::Rows(summary),
        ..,
    ] = month.blocks.as_slice()
    else {
        panic!("the month has no limits and summary: {month:?}");
    };
    assert_eq!(
        limits
            .iter()
            .map(|meter| (meter.value.as_deref().unwrap_or_default(), meter.progress))
            .collect::<Vec<_>>(),
        [
            ("Reset at 1 December 13:30", None),
            ("Reset at 5 December 00:00", None)
        ]
    );
    assert_eq!(
        rows(summary),
        [
            ("Tokens", "173.0k+".to_owned()),
            ("At list prices", "\u{2265} $0.24".to_owned()),
            ("Saved by the cache", "\u{2265} $0.22".to_owned()),
        ]
    );
}

fn rows(rows: &[Row]) -> Vec<(&str, String)> {
    rows.iter()
        .map(|row| (row.title.as_str(), row.value.clone().unwrap_or_default()))
        .collect()
}

fn loaded(home: &Path, seconds: u64) -> LoadedPlugin {
    let rollouts = LoadedPlugin::start(PACKAGE, home, Arc::new(Recorded::new([])));
    rollouts.set_time(Moment {
        seconds,
        offset_seconds: 0,
    });
    rollouts
}

fn indicator(rollouts: &LoadedPlugin, access: &Access) -> String {
    match rollouts.ask(Question::Indicator, access) {
        Ok(Answer::Indicator(Some(indicator))) => {
            assert_eq!(indicator.label, "Codex usage");
            indicator.value
        }
        other => panic!("the indicator was not answered: {other:?}"),
    }
}

fn answered(rollouts: &LoadedPlugin, question: Question) -> Panel {
    match rollouts.ask(question, &granted()) {
        Ok(Answer::Panel(panel) | Answer::Command(Some(panel))) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn granted() -> Access {
    Access {
        hosts: BTreeSet::new(),
        paths: PATHS.into_iter().map(str::to_owned).collect(),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}
