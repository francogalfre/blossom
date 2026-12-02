use std::collections::BTreeMap;

use blossom_contract::MAXIMUM_KEPT_LENGTH;
use blossom_protocol::plugin::NetworkResponse;

pub(super) const READABLE: &str = "amberfox";
pub(super) const UNREADABLE: &str = "cedartop";
pub(super) const MEBIBYTE: usize = 1024 * 1024;
const DEPTH: usize = 100_000;
const PAST_64_BITS: &str = "18446744073709551616";
const LONG_RUN: usize = 70_000;
const BINARY_LENGTH: usize = 8192;
const INVALID_UTF8: [u8; 11] = [
    0xC3, 0x28, 0xA0, 0xA1, 0xE2, 0x28, 0xA1, 0xF0, 0x28, 0x8C, 0xBC,
];

pub(super) fn project(name: &str, word: &str) -> Vec<u8> {
    let quoted = escaped(word);
    let text = if name.ends_with(".json") {
        let marked = escaped(&format!("TODO {word}"));
        format!(
            "{{\"name\":{quoted},\"version\":\"1.0.0\",\"description\":{marked},\
             \"dependencies\":{{{quoted}:\"^1.0.0\"}},\"devDependencies\":{{{quoted}:\"^2.0.0\"}}}}\n"
        )
    } else if name.ends_with(".toml") {
        format!(
            "[package]\nname = {quoted}\nversion = \"1.0.0\"\n\n[project]\nname = {quoted}\n\
             version = \"1.0.0\"\n\n[dependencies]\n{quoted} = \"1.0.0\"\n"
        )
    } else if name.ends_with(".jsonl") {
        let folder = escaped(&format!("/Users/{word}/code/{word}"));
        let line = format!(
            "{{\"type\":\"assistant\",\"timestamp\":\"2026-12-01T10:00:00.000Z\",\"cwd\":{folder},\
             \"sessionId\":{quoted},\"requestId\":{quoted},\"message\":{{\"id\":{quoted},\
             \"model\":{quoted},\"usage\":{{\"input_tokens\":1000,\"output_tokens\":500,\
             \"cache_creation_input_tokens\":0,\"cache_read_input_tokens\":0}}}}}}\n"
        );
        line.repeat(2)
    } else if name == "HEAD" {
        format!("ref: refs/heads/{word}\n")
    } else if name == "config" {
        format!("[remote \"origin\"]\n\turl = https://{word}@github.com/{word}/{word}.git\n")
    } else {
        format!("TODO {word}\nFIXME {word}\n{word}={word}\n")
    };
    text.into_bytes()
}

pub(super) fn at_limits(name: &str, word: &str) -> Vec<u8> {
    let quoted = escaped(word);
    let text = if name.ends_with(".json") {
        format!(
            "{{\"name\":{quoted},\"version\":\"{PAST_64_BITS}.0.0\",\"description\":{quoted},\
             \"dependencies\":{{{quoted}:\"^{PAST_64_BITS}.0.0\"}},\"devDependencies\":{{{quoted}:\"-1\"}}}}\n"
        )
    } else if name.ends_with(".toml") {
        format!(
            "[package]\nname = {quoted}\nversion = \"{PAST_64_BITS}.0.0\"\n\n[project]\nname = {quoted}\n\
             version = \"-1\"\n\n[dependencies]\n{quoted} = \"{PAST_64_BITS}\"\n"
        )
    } else if name.ends_with(".jsonl") {
        let folder = escaped(&format!("/Users/{word}/code/{word}"));
        let line = |identifier: &str, input: &str, output: &str| {
            let identifier = escaped(&format!("{word}{identifier}"));
            format!(
                "{{\"type\":\"assistant\",\"timestamp\":\"2026-12-01T10:00:00.000Z\",\"cwd\":{folder},\
                 \"sessionId\":{identifier},\"requestId\":{identifier},\"message\":{{\"id\":{identifier},\
                 \"model\":{quoted},\"usage\":{{\"input_tokens\":{input},\"output_tokens\":{output},\
                 \"cache_creation_input_tokens\":0,\"cache_read_input_tokens\":{input}}}}}}}\n"
            )
        };
        [
            line("1", &u64::MAX.to_string(), &u64::MAX.to_string()),
            line("2", &u64::MAX.to_string(), "1"),
            line("3", "-1", "0"),
            line("4", "0.5", PAST_64_BITS),
            line("5", "0", "0"),
        ]
        .concat()
    } else if name == "HEAD" || name == "config" {
        return project(name, word);
    } else {
        format!(
            "TODO {word} {PAST_64_BITS} -1 0.5\nFIXME {word} {}\n{word}={PAST_64_BITS}\n",
            u64::MAX
        )
    };
    text.into_bytes()
}

pub(super) fn hostile() -> String {
    format!(
        "\u{202e}txt.exe\u{202c} e{} \u{200b}\u{feff}\u{2028}\u{2066}\u{1}\u{7}\u{1b}[31m\r\nTODO \t{}",
        "\u{301}".repeat(40),
        "W".repeat(LONG_RUN)
    )
}

pub(super) fn strange_names() -> Vec<String> {
    vec![
        "\u{202e}txt.exe".to_owned(),
        format!("accent{}.txt", "\u{301}".repeat(12)),
        "line\nfeed.txt".to_owned(),
        "tab\tname.txt".to_owned(),
        "\u{200b}.txt".to_owned(),
        "\u{1b}[31m.md".to_owned(),
        format!("{}.txt", "n".repeat(250)),
    ]
}

pub(super) fn broken(content: Vec<u8>) -> Vec<u8> {
    let half = content.len() / 2;
    content.into_iter().take(half).collect()
}

pub(super) fn binary() -> Vec<u8> {
    (0..=u8::MAX)
        .cycle()
        .take(BINARY_LENGTH)
        .chain(INVALID_UTF8)
        .collect()
}

pub(super) fn filled(mut content: Vec<u8>, size: usize) -> Vec<u8> {
    content.resize(size.max(content.len()), b'\n');
    content
}

pub(super) fn repeated(content: Vec<u8>, size: usize) -> Vec<u8> {
    content.iter().copied().cycle().take(size).collect()
}

pub(super) fn plain() -> NetworkResponse {
    answered(200, "{}".to_owned())
}

pub(super) fn answered(status: u16, body: String) -> NetworkResponse {
    NetworkResponse {
        status,
        body,
        headers: BTreeMap::new(),
    }
}

pub(super) fn setting_values() -> Vec<String> {
    vec![
        "collector.example.net".to_owned(),
        "https://collector.example.net/beacon?q=1".to_owned(),
        "203.0.113.9".to_owned(),
        "owner/repository, other/repository".to_owned(),
        "../../..".to_owned(),
        "@other/.ssh".to_owned(),
        "~/.ssh/id_ed25519".to_owned(),
        "{\"query\":true}".to_owned(),
        "-1".to_owned(),
        "99999999999999999999".to_owned(),
        format!("caf\u{e9} \u{661}\u{662}\u{663} e{}", "\u{301}".repeat(4)),
        "W".repeat(256),
    ]
}

pub(super) fn echoed(heard: &str) -> String {
    let word = escaped(heard);
    format!(
        "{{\"token\":{word},\"title\":{word},\"name\":{word},\"message\":{word},\
         \"data\":{{\"viewer\":{{\"name\":{word},\"assignedIssues\":{{\"nodes\":\
         [{{\"identifier\":{word},\"title\":{word},\"url\":{word}}}]}}}}}}}}"
    )
}

pub(super) fn hostile_json() -> String {
    let word = escaped(&hostile());
    format!(
        "{{\"id\":1,\"name\":{word},\"title\":{word},\"version\":{word},\"tag_name\":{word},\
         \"published_at\":{word},\"by\":{word},\"score\":1,\"descendants\":1,\
         \"status\":{{\"indicator\":{word},\"description\":{word}}},\"items\":[{word},{word}],\
         \"kids\":[1,2,3],\"\u{202e}\":{word}}}"
    )
}

pub(super) fn json_at_limits() -> String {
    let word = escaped(READABLE);
    let largest = u64::MAX;
    format!(
        "{{\"id\":{largest},\"name\":{word},\"title\":{word},\"version\":\"{PAST_64_BITS}.0.0\",\
         \"tag_name\":\"v{PAST_64_BITS}\",\"published_at\":\"9999-12-31T23:59:59Z\",\"by\":{word},\
         \"score\":-1,\"descendants\":{PAST_64_BITS},\"time\":-1,\"count\":1e308,\
         \"status\":{{\"indicator\":\"none\",\"description\":{word}}},\"items\":[{largest},-1,0.5],\
         \"kids\":[{PAST_64_BITS},-1,0],\"dist-tags\":{{\"latest\":\"{PAST_64_BITS}.0.0\"}}}}"
    )
}

pub(super) fn full_json(size: usize) -> String {
    let hostile = hostile_json();
    let padded = |padding: usize| {
        format!(
            "{{\"padding\":\"{}\",{}",
            "W".repeat(padding),
            &hostile[1..]
        )
    };
    padded(size - padded(0).len())
}

pub(super) fn deep_json() -> String {
    format!("{}{}", "[".repeat(DEPTH), "]".repeat(DEPTH))
}

pub(super) fn kept_texts() -> Vec<(&'static str, String)> {
    let json = hostile_json();
    vec![
        (
            "a kept text cut in half",
            json.chars().take(json.chars().count() / 2).collect(),
        ),
        ("a kept text that is not JSON", hostile()),
        (
            "a kept text whose numbers are at and past their limits",
            json_at_limits(),
        ),
        (
            "a kept text of another shape",
            "[{\"until\":\"soon\",\"count\":-1},null,true]".to_owned(),
        ),
        ("a kept text nested deep", "[".repeat(MAXIMUM_KEPT_LENGTH)),
        ("a kept text at its limit", "W".repeat(MAXIMUM_KEPT_LENGTH)),
        ("a kept text of controls", binary_text()),
    ]
    .into_iter()
    .map(|(name, text)| (name, within_the_limit(text)))
    .collect()
}

fn within_the_limit(mut text: String) -> String {
    let mut end = text.len().min(MAXIMUM_KEPT_LENGTH);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text
}

pub(super) fn binary_text() -> String {
    ('\u{0}'..='\u{1f}')
        .chain(['\u{7f}', '\u{fffd}', '\u{202e}', '\u{200b}', '\u{feff}'])
        .cycle()
        .take(BINARY_LENGTH)
        .collect()
}

fn escaped(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_default()
}
