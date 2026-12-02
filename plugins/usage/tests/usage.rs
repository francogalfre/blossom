use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use blossom_harness::{
    Access, Answer, Block, CommandIdentifier, FolderName, LoadedPlugin, Meter, Moment, Panel,
    Progress, Question, Recorded, Row, TemporaryFolder,
};

const PACKAGE: &str = "blossom-usage";
const PATHS: [&str; 2] = ["~/.claude/projects", "~/.config/claude/projects"];
const FOLDER: &str = "projects";
const NOON_OF_THE_FIRST_OF_DECEMBER: u64 = 1_796_126_400;
const SECONDS_IN_A_DAY: u64 = 86_400;
const BLOSSOM: &str = "-Users-someone-code-blossom";
const NOTCH: &str = "-Users-someone-code-notch";
const STREAM: &str = "-Users-someone-code-stream";

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        fs::create_dir_all(folder.path().join("home")).unwrap();
        fs::create_dir_all(folder.path().join("elsewhere")).unwrap();
        Self { folder }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    fn log(self, path: &str, content: &[u8], days_before: u64) -> Self {
        let file = self.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, content).unwrap();
        let modified = NOON_OF_THE_FIRST_OF_DECEMBER - days_before * SECONDS_IN_A_DAY;
        File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(modified))
            .unwrap();
        self
    }

    fn furnished(self) -> Self {
        self.log(
            &format!(".claude/projects/{BLOSSOM}/0a1b2c3d.jsonl"),
            include_bytes!("../fixtures/blossom.jsonl"),
            0,
        )
        .log(
            &format!(".claude/projects/{NOTCH}/0a1b2c3d/subagents/agent-1.jsonl"),
            include_bytes!("../fixtures/notch.jsonl"),
            0,
        )
        .log(
            &format!(".claude/projects/{BLOSSOM}/older.jsonl"),
            &line(
                "2026-11-29T10:00:00.000Z",
                "msg_old",
                "/Users/someone/code/blossom",
                999_999,
            ),
            2,
        )
    }
}

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_to_read_only_the_folders_of_the_logs_of_claude_code() {
    let home = Home::new("usage-describe");
    let usage = loaded(&home.path());
    let description = usage.description();

    assert_eq!(description.display_name, "Usage");
    assert_eq!(description.asks, granted());
    assert_eq!(
        description
            .folders
            .iter()
            .map(|folder| (folder.name.0.as_str(), folder.title.as_str()))
            .collect::<Vec<_>>(),
        [(FOLDER, "Projects folder of Claude Code")]
    );
    assert!(description.contributions.has_indicator);
    assert!(description.contributions.has_panel);
    assert_eq!(
        description
            .contributions
            .commands
            .iter()
            .map(|command| (command.identifier.0.as_str(), command.title.as_str()))
            .collect::<Vec<_>>(),
        [
            ("today", "Today"),
            ("week", "Last 7 days"),
            ("month", "This month")
        ]
    );
}

#[test]
fn without_its_folders_it_reads_nothing_and_says_what_it_needs() {
    let refused = Home::new("usage-refused").furnished();
    let missing = Home::new("usage-missing");

    assert_eq!(value(&refused.path(), &Access::default()), "Not granted");
    let not_granted = panel(&refused.path(), &Access::default());
    assert_eq!(
        not_granted.subtitle.as_deref(),
        Some("Turn on its files or choose its folder in Settings to read the logs of Claude Code")
    );
    assert_eq!(value(&missing.path(), &granted()), "No logs");
    assert_eq!(value(&missing.path(), &chosen("~/nowhere")), "No logs");
    let empty = panel(&missing.path(), &granted());
    assert_eq!(
        empty.subtitle.as_deref(),
        Some(
            "No logs of Claude Code in ~/.claude/projects, ~/.config/claude/projects or its folder"
        )
    );
}

#[test]
fn it_adds_the_tokens_of_today_once_each_by_project() {
    let home = Home::new("usage-counted").furnished();

    assert_eq!(value(&home.path(), &granted()), "1.0M today");
    let panel = panel(&home.path(), &granted());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Claude Code today, 1 December 2026")
    );
    let [
        Block::Rows(summary),
        Block::Rows(models),
        Block::Meters(meters),
        Block::Chips(chips),
        Block::Buttons(buttons),
    ] = panel.blocks.as_slice()
    else {
        panic!("the panel is not a summary, models, meters, chips and buttons: {panel:?}");
    };
    assert_eq!(
        rows(summary),
        [
            ("Tokens", "1.0M".to_owned()),
            ("At list prices", "$0.10".to_owned()),
            ("Saved by the cache", "$0.91".to_owned())
        ]
    );
    assert_eq!(
        summary[1].subtitle.as_deref(),
        Some("Anthropic prices of 2 December 2026; an estimate, not a bill")
    );
    assert_eq!(
        rows(models),
        [
            ("claude-haiku-4-5", "$0.10".to_owned()),
            ("claude-opus-4-6", "$0.00".to_owned())
        ]
    );
    assert_eq!(models[1].subtitle.as_deref(), Some("4.5k tokens"));
    assert_eq!(
        meters
            .iter()
            .map(|meter| (
                meter.label.as_str(),
                meter.value.as_deref().unwrap_or_default()
            ))
            .collect::<Vec<_>>(),
        [("notch", "1.0M"), ("blossom", "4.5k")]
    );
    assert_eq!(
        buttons
            .iter()
            .map(|button| button.label.as_str())
            .collect::<Vec<_>>(),
        ["Last 7 days", "This month"]
    );
    let progresses: Vec<Progress> = meters.iter().filter_map(|meter| meter.progress).collect();
    let [notch, blossom] = progresses.as_slice() else {
        panic!("every meter has no progress: {meters:?}");
    };
    assert_eq!(notch.total(), blossom.total());
    assert_eq!(notch.completed() + blossom.completed(), notch.total());
    assert!(notch.completed() > blossom.completed());
    assert_eq!(
        chips,
        &[
            "Input 160",
            "Output 55",
            "Cache written 300",
            "Cache read 1.0M"
        ]
    );
}

#[test]
fn a_response_written_on_several_lines_counts_the_largest_of_each_kind_once() {
    let home = Home::new("usage-streaming").log(
        &format!(".claude/projects/{STREAM}/0a1b2c3d.jsonl"),
        include_bytes!("../fixtures/streaming.jsonl"),
        0,
    );

    assert_eq!(value(&home.path(), &granted()), "22.0k today");
    let panel = panel(&home.path(), &granted());
    let [
        Block::Rows(summary),
        Block::Rows(_),
        Block::Meters(meters),
        Block::Chips(chips),
        Block::Buttons(_),
    ] = panel.blocks.as_slice()
    else {
        panic!("the panel is not a summary, models, meters, chips and buttons: {panel:?}");
    };
    assert_eq!(summary[1].value.as_deref(), Some("\u{2265} $0.04"));
    assert_eq!(meters.len(), 1);
    assert_eq!(meters[0].value.as_deref(), Some("22.0k"));
    assert_eq!(
        chips,
        &[
            "Input 4",
            "Output 1.4k",
            "Cache written 600",
            "Cache read 20.0k"
        ]
    );
}

#[test]
fn a_response_whose_lines_lie_in_two_windows_counts_the_same() {
    let fixture = include_str!("../fixtures/streaming.jsonl");
    let lines: Vec<&str> = fixture.lines().collect();
    let filler = format!(
        "{{\"type\":\"user\",\"timestamp\":\"2026-12-01T11:00:02.000Z\",\"message\":{{\"content\":\"{}\"}}}}\n",
        "s".repeat(1000)
    );
    let mut content = String::new();
    for line in &lines[..2] {
        content.push_str(line);
        content.push('\n');
    }
    while content.len() < 1200 * 1024 {
        content.push_str(&filler);
    }
    for line in &lines[2..] {
        content.push_str(line);
        content.push('\n');
    }
    let home = Home::new("usage-straddling").log(
        &format!(".claude/projects/{STREAM}/0a1b2c3d.jsonl"),
        content.as_bytes(),
        0,
    );

    assert_eq!(value(&home.path(), &granted()), "22.0k today");
}

#[test]
fn the_logs_may_also_live_under_the_configuration_folder() {
    let home = Home::new("usage-configuration").log(
        &format!(".config/claude/projects/{NOTCH}/0a1b2c3d.jsonl"),
        include_bytes!("../fixtures/notch.jsonl"),
        0,
    );

    assert_eq!(value(&home.path(), &granted()), "1.0M today");
}

#[test]
fn the_logs_of_another_configuration_folder_are_read_from_the_folder_chosen_for_them() {
    let home = Home::new("usage-chosen").log(
        &format!("work/claude/projects/{NOTCH}/0a1b2c3d.jsonl"),
        include_bytes!("../fixtures/notch.jsonl"),
        0,
    );
    let both = Access {
        folders: chosen("~/work/claude/projects").folders,
        ..granted()
    };

    assert_eq!(
        value(&home.path(), &chosen("~/work/claude/projects")),
        "1.0M today"
    );
    assert_eq!(value(&home.path(), &both), "1.0M today");
    assert_eq!(value(&home.path(), &granted()), "No logs");
}

#[test]
fn a_log_reached_both_by_its_path_and_by_the_folder_chosen_counts_once() {
    let unkeyed = "{\"type\":\"assistant\",\"message\":{\"usage\":{\"input_tokens\":7,\"output_tokens\":0}},\"timestamp\":\"2026-12-01T08:30:00.000Z\"}\n";
    let home = Home::new("usage-twice").log(
        &format!(".claude/projects/{BLOSSOM}/0a1b2c3d.jsonl"),
        unkeyed.as_bytes(),
        0,
    );
    let both = Access {
        folders: chosen("~/.claude/projects").folders,
        ..granted()
    };

    assert_eq!(value(&home.path(), &granted()), "7 today");
    assert_eq!(value(&home.path(), &both), "7 today");
}

#[test]
fn a_long_log_is_read_back_from_its_end_through_a_line_longer_than_a_window() {
    let mut content = Vec::new();
    content.extend(line("2026-11-30T08:00:00.000Z", "msg_early", "/a/early", 7));
    let filler = format!(
        "{{\"type\":\"user\",\"timestamp\":\"2026-12-01T08:00:00.000Z\",\"message\":{{\"content\":\"{}\"}}}}\n",
        "x".repeat(2000)
    );
    content.extend(line("2026-12-01T08:00:00.000Z", "msg_first", "/a/long", 1));
    for _ in 0..2500 {
        content.extend(filler.as_bytes());
    }
    content.extend(format!("{}\n", "y".repeat(3 * 1024 * 1024)).as_bytes());
    content.extend(line("2026-12-01T09:00:00.000Z", "msg_last", "/a/long", 2));
    let home = Home::new("usage-long").log(
        &format!(".claude/projects/{BLOSSOM}/long.jsonl"),
        &content,
        0,
    );

    assert_eq!(value(&home.path(), &granted()), "3+ today");
}

#[test]
fn hostile_logs_are_shown_plain_skipped_or_counted_as_read_in_part() {
    let home = Home::new("usage-hostile")
        .log(
            &format!(".claude/projects/{BLOSSOM}/hidden.jsonl"),
            &line(
                "2026-12-01T09:00:00.000Z",
                "msg_hidden",
                "/a/ev\u{202e}il\u{7}",
                5,
            ),
            0,
        )
        .log(
            &format!(".claude/projects/{BLOSSOM}/binary.jsonl"),
            &[0xff, 0xfe, 0x00, b'\n'],
            0,
        );
    symlink(
        home.folder.path().join("elsewhere"),
        home.path().join(".claude/projects/linked"),
    )
    .unwrap();
    fs::write(
        home.folder.path().join("elsewhere/secret.jsonl"),
        line(
            "2026-12-01T09:00:00.000Z",
            "msg_secret",
            "/secret",
            1_000_000,
        ),
    )
    .unwrap();

    assert_eq!(value(&home.path(), &granted()), "5+ today");
    let panel = panel(&home.path(), &granted());
    assert_eq!(meters(&panel)[0].label, "ev il");
}

#[test]
fn many_large_logs_of_one_day_are_read_up_to_its_limits_and_said_in_part() {
    let mut home = Home::new("usage-heavy");
    let mut log = Vec::new();
    log.extend(line("2026-12-01T00:00:01.000Z", "msg_start", "/a/heavy", 1));
    while log.len() < 1024 * 1024 {
        log.extend(format!("{{\"type\":\"user\",\"timestamp\":\"2026-12-01T09:00:00.000Z\",\"message\":{{\"content\":\"{}\"}}}}\n", "z".repeat(1000)).as_bytes());
    }
    for index in 0..30 {
        let mut unique = log.clone();
        unique.extend(line(
            "2026-12-01T09:00:00.000Z",
            &format!("msg_{index}"),
            "/a/heavy",
            1,
        ));
        home = home.log(
            &format!(".claude/projects/{BLOSSOM}/{index}.jsonl"),
            &unique,
            0,
        );
    }

    let value = value(&home.path(), &granted());
    assert!(value.ends_with("+ today"), "{value}");
}

#[test]
fn logs_of_short_lines_built_to_spend_the_call_are_read_in_part() {
    let short = "\"usage\"\"timestamp\":\"2026-12-01T09:00:00\n".repeat(4 * 1024 * 1024 / 40);
    let mut home = Home::new("usage-short");
    for index in 0..2 {
        let mut log = line("2026-12-01T09:00:00.000Z", "msg_short", "/a/short", 1);
        log.extend(short.as_bytes());
        home = home.log(
            &format!(".claude/projects/{BLOSSOM}/{index}.jsonl"),
            &log,
            0,
        );
    }

    let value = value(&home.path(), &granted());
    assert!(value.ends_with("+ today"), "{value}");
}

#[test]
fn a_hidden_folder_or_log_is_never_read() {
    let home = Home::new("usage-hidden")
        .log(
            &format!(".claude/projects/.{BLOSSOM}/0a1b2c3d.jsonl"),
            &line("2026-12-01T09:00:00.000Z", "msg_hidden", "/a/hidden", 7),
            0,
        )
        .log(
            &format!(".claude/projects/{BLOSSOM}/.hidden.jsonl"),
            &line("2026-12-01T09:00:00.000Z", "msg_dot", "/a/dot", 7),
            0,
        );

    assert_eq!(value(&home.path(), &granted()), "No logs");
}

#[test]
fn a_line_near_the_start_of_a_log_a_little_longer_than_a_window_counts_once() {
    let filler = format!(
        "{{\"type\":\"user\",\"timestamp\":\"2026-12-01T08:00:00.000Z\",\"message\":{{\"content\":\"{}\"}}}}\n",
        "f".repeat(1000)
    );
    let unkeyed = "{\"type\":\"assistant\",\"message\":{\"usage\":{\"input_tokens\":7,\"output_tokens\":0}},\"timestamp\":\"2026-12-01T08:30:00.000Z\"}\n";
    let mut content = Vec::new();
    while content.len() < 512 * 1024 {
        content.extend(filler.as_bytes());
    }
    content.extend(unkeyed.as_bytes());
    while content.len() < 1200 * 1024 {
        content.extend(filler.as_bytes());
    }
    content.extend(line("2026-12-01T09:00:00.000Z", "msg_last", "/a/edge", 1));
    let home = Home::new("usage-edge").log(
        &format!(".claude/projects/{BLOSSOM}/edge.jsonl"),
        &content,
        0,
    );

    assert_eq!(value(&home.path(), &granted()), "8 today");
}

#[test]
fn a_project_without_its_folder_in_the_log_is_named_by_the_last_word_of_its_folder() {
    let home = Home::new("usage-unnamed").log(
        &format!(".claude/projects/{NOTCH}/0a1b2c3d.jsonl"),
        b"{\"message\":{\"id\":\"msg_1\",\"usage\":{\"input_tokens\":3}},\"requestId\":\"req_1\",\"timestamp\":\"2026-12-01T09:00:00.000Z\"}\n",
        0,
    );

    let panel = panel(&home.path(), &granted());
    assert_eq!(meters(&panel)[0].label, "notch");
    let [Block::Rows(summary), Block::Rows(models), ..] = panel.blocks.as_slice() else {
        panic!("the panel has no summary and models: {panel:?}");
    };
    assert_eq!(summary[1].value.as_deref(), Some("No price"));
    assert_eq!(
        rows(models),
        [("A model the logs do not name", "No price".to_owned())]
    );
}

#[test]
fn the_last_7_days_and_this_month_are_counted_by_day_and_priced() {
    let home = Home::new("usage-periods").log(
        &format!(".claude/projects/{BLOSSOM}/periods.jsonl"),
        &[
            modeled("2026-11-26T10:00:00.000Z", "msg_before", 1_000_000),
            modeled("2026-11-28T10:00:00.000Z", "msg_week", 2_000_000),
            modeled("2026-12-01T09:00:00.000Z", "msg_month", 300_000),
            modeled("2026-12-03T08:00:00.000Z", "msg_today", 40_000),
        ]
        .concat(),
        0,
    );
    let usage = loaded(&home.path());
    usage.set_time(Moment {
        seconds: NOON_OF_THE_FIRST_OF_DECEMBER + 2 * SECONDS_IN_A_DAY,
        offset_seconds: 0,
    });

    let week = commanded(&usage, "week");
    assert_eq!(
        week.subtitle.as_deref(),
        Some("Claude Code in the last 7 days, to 3 December 2026")
    );
    let [
        Block::Rows(summary),
        Block::Rows(models),
        Block::Meters(days),
        Block::Meters(_),
        Block::Chips(_),
        Block::Buttons(buttons),
    ] = week.blocks.as_slice()
    else {
        panic!("the week is not a summary, models, days, projects, chips and buttons: {week:?}");
    };
    assert_eq!(
        rows(summary),
        [
            ("Tokens", "2.3M".to_owned()),
            ("At list prices", "$7.02".to_owned())
        ]
    );
    assert_eq!(rows(models), [("claude-sonnet-4-6", "$7.02".to_owned())]);
    assert_eq!(
        days.iter()
            .map(|meter| (
                meter.label.as_str(),
                meter.value.as_deref().unwrap_or_default()
            ))
            .collect::<Vec<_>>(),
        [
            ("Friday 27 November", "0, $0.00"),
            ("Saturday 28 November", "2.0M, $6.00"),
            ("Sunday 29 November", "0, $0.00"),
            ("Monday 30 November", "0, $0.00"),
            ("Tuesday 1 December", "300.0k, $0.90"),
            ("Wednesday 2 December", "0, $0.00"),
            ("Thursday 3 December", "40.0k, $0.12"),
        ]
    );
    assert_eq!(
        buttons
            .iter()
            .map(|button| button.label.as_str())
            .collect::<Vec<_>>(),
        ["Today", "This month"]
    );

    let month = commanded(&usage, "month");
    assert_eq!(
        month.subtitle.as_deref(),
        Some("Claude Code in December 2026")
    );
    let [Block::Rows(summary), _, Block::Meters(days), ..] = month.blocks.as_slice() else {
        panic!("the month has no summary and days: {month:?}");
    };
    assert_eq!(
        rows(summary),
        [
            ("Tokens", "340.0k".to_owned()),
            ("At list prices", "$1.02".to_owned())
        ]
    );
    assert_eq!(days.len(), 3);
}

#[test]
fn today_is_the_day_of_the_local_time_and_a_day_without_use_counts_nothing() {
    let home = Home::new("usage-local").log(
        &format!(".claude/projects/{BLOSSOM}/late.jsonl"),
        &[
            line("2026-11-30T02:00:00.000Z", "msg_yesterday", "/a/late", 100),
            line("2026-11-30T04:00:00.000Z", "msg_evening", "/a/late", 20),
            line("2026-12-01T02:00:00.000Z", "msg_night", "/a/late", 3),
            line("2026-12-01T03:00:00.000Z", "msg_tomorrow", "/a/late", 4_000),
        ]
        .concat(),
        0,
    );
    let one_in_the_morning = NOON_OF_THE_FIRST_OF_DECEMBER - 11 * 60 * 60;
    let three_hours_behind = -3 * 60 * 60;

    assert_eq!(
        value_at(
            &home.path(),
            &granted(),
            one_in_the_morning,
            three_hours_behind
        ),
        "23 today"
    );
    assert_eq!(
        value_at(&home.path(), &granted(), one_in_the_morning, 0),
        "4.0k today"
    );
    assert_eq!(
        value_at(
            &home.path(),
            &granted(),
            NOON_OF_THE_FIRST_OF_DECEMBER + 2 * SECONDS_IN_A_DAY,
            0
        ),
        "0 today"
    );
}

fn line(timestamp: &str, message: &str, cwd: &str, input: u64) -> Vec<u8> {
    format!(
        "{{\"cwd\":{},\"message\":{{\"id\":\"{message}\",\"role\":\"assistant\",\"usage\":{{\"input_tokens\":{input},\"output_tokens\":0}}}},\"requestId\":\"req_{message}\",\"type\":\"assistant\",\"timestamp\":\"{timestamp}\"}}\n",
        quoted(cwd)
    )
    .into_bytes()
}

fn modeled(timestamp: &str, message: &str, input: u64) -> Vec<u8> {
    format!(
        "{{\"cwd\":\"/a/periods\",\"message\":{{\"id\":\"{message}\",\"model\":\"claude-sonnet-4-6\",\"role\":\"assistant\",\"usage\":{{\"input_tokens\":{input},\"output_tokens\":0}}}},\"requestId\":\"req_{message}\",\"type\":\"assistant\",\"timestamp\":\"{timestamp}\"}}\n"
    )
    .into_bytes()
}

fn rows(rows: &[Row]) -> Vec<(&str, String)> {
    rows.iter()
        .map(|row| (row.title.as_str(), row.value.clone().unwrap_or_default()))
        .collect()
}

fn meters(panel: &Panel) -> &[Meter] {
    panel
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::Meters(meters) => Some(meters.as_slice()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the panel has no meters: {panel:?}"))
}

fn commanded(usage: &LoadedPlugin, command: &str) -> Panel {
    match usage.ask(
        Question::Command(CommandIdentifier(command.to_owned())),
        &granted(),
    ) {
        Ok(Answer::Command(Some(panel))) => panel,
        other => panic!("the command {command} was not answered with a panel: {other:?}"),
    }
}

fn quoted(text: &str) -> String {
    let escaped: String = text
        .chars()
        .map(|character| match character {
            '"' => "\\\"".to_owned(),
            '\\' => "\\\\".to_owned(),
            character if (character as u32) < 0x20 || !character.is_ascii() => {
                format!("\\u{:04x}", character as u32)
            }
            character => character.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

fn loaded(home: &Path) -> LoadedPlugin {
    let usage = LoadedPlugin::start(PACKAGE, home, Arc::new(Recorded::new([])));
    usage.set_time(Moment {
        seconds: NOON_OF_THE_FIRST_OF_DECEMBER,
        offset_seconds: 0,
    });
    usage
}

fn value(home: &Path, access: &Access) -> String {
    value_at(home, access, NOON_OF_THE_FIRST_OF_DECEMBER, 0)
}

fn value_at(home: &Path, access: &Access, seconds: u64, offset_seconds: i32) -> String {
    let usage = loaded(home);
    usage.set_time(Moment {
        seconds,
        offset_seconds,
    });
    match usage.ask(Question::Indicator, access) {
        Ok(Answer::Indicator(Some(indicator))) => {
            assert_eq!(indicator.label, "Usage");
            indicator.value
        }
        other => panic!("the indicator was not answered: {other:?}"),
    }
}

fn panel(home: &Path, access: &Access) -> Panel {
    match loaded(home).ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn chosen(folder: &str) -> Access {
    Access {
        folders: BTreeMap::from([(FolderName(FOLDER.to_owned()), folder.to_owned())]),
        ..Access::default()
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
