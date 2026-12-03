use blossom_application::connection::{Hooks, HooksFault};
use serde_json::Value;

use super::{Format, Layout, Shape, Template, inspect, installed, removed};

const CLAUDE: &str = include_str!("../../../../../adapters/claude/settings.json");
const CODEX: &str = include_str!("../../../../../adapters/codex/hooks.json");
const GEMINI: &str = include_str!("../../../../../adapters/gemini/settings.json");
const CURSOR: &str = include_str!("../../../../../adapters/cursor/hooks.json");
const COPILOT: &str = include_str!("../../../../../adapters/copilot/hooks.json");
const ANTIGRAVITY: &str = include_str!("../../../../../adapters/antigravity/hooks.json");
const GROK: &str = include_str!("../../../../../adapters/grok/hooks.json");
const KIRO: &str = include_str!("../../../../../adapters/kiro/hooks.json");
const ZCODE: &str = include_str!("../../../../../adapters/zcode/config.json");

const THEIRS: &str = r#"{
  "model": "opus",
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "say done"
          }
        ]
      }
    ],
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "~/bin/guard"
          }
        ]
      }
    ]
  },
  "env": {
    "TOKEN": "aé\"b"
  }
}
"#;

#[test]
fn a_missing_or_blank_file_becomes_the_hooks_of_blossom_alone() {
    let (template, layout) = claude();

    assert_eq!(
        installed("", &template, &layout),
        Ok(Some(CLAUDE.to_owned()))
    );
    assert_eq!(
        installed(" \n\t", &template, &layout),
        Ok(Some(CLAUDE.to_owned()))
    );
    assert_eq!(inspect(CLAUDE, &template, &layout), Hooks::Complete);
    assert_eq!(removed("", &layout, None), Ok(None));
}

#[test]
fn the_hooks_of_blossom_go_after_the_hooks_of_the_user_and_nothing_of_theirs_changes() {
    let (template, layout) = claude();

    let written = installed(THEIRS, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert!(written.starts_with("{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\"\n"));
    assert!(written.contains(r#""TOKEN": "aé\"b""#));
    let stops = commands(&written, "Stop");
    assert_eq!(stops[0], "say done");
    assert!(stops[1].contains("Blossom/claude/socket"));
    assert_eq!(commands(&written, "PreToolUse")[0], "~/bin/guard");
    assert_eq!(without_blossom(&written, "claude"), parsed(THEIRS));
}

#[test]
fn connecting_twice_writes_once_and_disconnecting_gives_the_file_back_as_it_was() {
    let (template, layout) = claude();
    let written = installed(THEIRS, &template, &layout).unwrap().unwrap();

    assert_eq!(installed(&written, &template, &layout), Ok(None));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(THEIRS.to_owned()))
    );
    assert_eq!(removed(THEIRS, &layout, None), Ok(None));
}

#[test]
fn a_file_without_hooks_gets_them_and_loses_them_again_byte_for_byte() {
    let (template, layout) = claude();
    let original = "{\n    \"theme\": \"dark\",\n    \"model\": \"opus\"\n}";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.contains("\n    \"hooks\": {\n        \"UserPromptSubmit\": [\n"));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn a_hook_of_the_user_inside_a_group_of_blossom_stays_where_it_is() {
    let (template, layout) = claude();
    let written = installed("{}", &template, &layout).unwrap().unwrap();
    let blossom_stop = commands(&written, "Stop")[0].clone();
    let mut value = parsed(&written);
    value["hooks"]["Stop"][0]["hooks"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"type": "command", "command": "say mine"}));
    let edited = serde_json::to_string_pretty(&value).unwrap();

    assert_eq!(inspect(&edited, &template, &layout), Hooks::Outdated);
    let cleaned = removed(&edited, &layout, None).unwrap().unwrap();
    assert_eq!(commands(&cleaned, "Stop"), ["say mine"]);
    assert!(!cleaned.contains("Blossom/claude/socket"));

    let repaired = installed(&edited, &template, &layout).unwrap().unwrap();
    assert_eq!(
        commands(&repaired, "Stop"),
        ["say mine", blossom_stop.as_str()]
    );
    assert_eq!(inspect(&repaired, &template, &layout), Hooks::Complete);
}

#[test]
fn hooks_of_blossom_the_user_edited_are_still_taken_out() {
    let (template, layout) = claude();
    let written = installed(THEIRS, &template, &layout).unwrap().unwrap();
    let edited = written.replacen("--max-time 1", "--max-time 3", 1);

    assert_eq!(inspect(&edited, &template, &layout), Hooks::Outdated);
    assert_eq!(removed(&edited, &layout, None), Ok(Some(THEIRS.to_owned())));
}

#[test]
fn a_missing_event_is_partial_and_connecting_again_completes_it() {
    let (template, layout) = claude();
    let written = installed("{}", &template, &layout).unwrap().unwrap();
    let mut value = parsed(&written);
    value["hooks"].as_object_mut().unwrap().remove("Stop");
    let partial = serde_json::to_string_pretty(&value).unwrap();

    assert_eq!(inspect(&partial, &template, &layout), Hooks::Partial);
    let repaired = installed(&partial, &template, &layout).unwrap().unwrap();
    assert_eq!(inspect(&repaired, &template, &layout), Hooks::Complete);
}

#[test]
fn hooks_of_the_user_before_and_after_those_of_blossom_keep_their_order() {
    let (template, layout) = claude();
    let written = installed(THEIRS, &template, &layout).unwrap().unwrap();
    let mut value = parsed(&written);
    value["hooks"]["Stop"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"hooks": [{"type": "command", "command": "say later"}]}));
    let later = serde_json::to_string_pretty(&value).unwrap();

    let cleaned = removed(&later, &layout, None).unwrap().unwrap();

    assert_eq!(commands(&cleaned, "Stop"), ["say done", "say later"]);
}

#[test]
fn the_spacing_between_entries_of_the_user_survives_connecting_and_disconnecting() {
    let (template, layout) = claude();
    let original = "{\n  \"a\": 1,\n  \"b\": 2,\n\n  \"c\": 3,\n  \"hooks\": {\n    \"Stop\": [\n      {\"hooks\": [{\"command\": \"one\"}]}, {\"hooks\": [{\"command\": \"two\"}]},\n\n      {\"hooks\": [{\"command\": \"three\"}]}\n    ]\n  }\n}\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.contains("\"b\": 2,\n\n  \"c\": 3"));
    assert!(written.contains(
        "{\"hooks\": [{\"command\": \"two\"}]},\n\n      {\"hooks\": [{\"command\": \"three\"}]}"
    ));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn only_the_whitespace_of_json_makes_a_file_blank() {
    let (template, layout) = claude();
    for text in ["\u{3000}", "\u{c}", "\u{b}", "\u{a0}", "\u{2028}"] {
        assert_eq!(
            inspect(text, &template, &layout),
            Hooks::LeftAlone(HooksFault::NotJson)
        );
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotJson)
        );
    }
}

#[test]
fn a_hook_that_only_mentions_the_socket_is_the_users() {
    let (template, layout) = claude();
    let original = r#"{"hooks": {"Stop": [{"hooks": [{"command": "test -S \"$HOME/Library/Application Support/Blossom/claude/socket\" && say up"}]}]}}"#;

    assert_eq!(inspect(original, &template, &layout), Hooks::Absent);
    assert_eq!(removed(original, &layout, None), Ok(None));
    let written = installed(original, &template, &layout).unwrap().unwrap();
    assert!(commands(&written, "Stop")[0].ends_with("&& say up"));
}

#[test]
fn a_file_that_is_not_strict_json_is_left_alone() {
    let (template, layout) = claude();
    for text in ["// mine\n{}", "{\"hooks\": {},}", "{\"a\": 1", "\u{feff}{}"] {
        assert_eq!(
            inspect(text, &template, &layout),
            Hooks::LeftAlone(HooksFault::NotJson)
        );
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotJson)
        );
        assert_eq!(removed(text, &layout, None), Err(HooksFault::NotJson));
    }
}

#[test]
fn a_shape_blossom_does_not_know_is_left_alone() {
    let (template, layout) = claude();
    for text in [
        "[]",
        "null",
        "{\"hooks\": []}",
        "{\"hooks\": \"none\"}",
        "{\"hooks\": {\"Stop\": {}}}",
        "{\"hooks\": {}, \"hooks\": {}}",
    ] {
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotUnderstood),
            "{text}"
        );
    }
}

#[test]
fn an_event_blossom_does_not_use_may_hold_anything() {
    let (template, layout) = claude();
    let original = "{\"hooks\": {\"Custom\": {\"anything\": true}}}";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(
        parsed(&written)["hooks"]["Custom"],
        parsed(original)["hooks"]["Custom"]
    );
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn a_file_on_one_line_stays_valid_and_keeps_what_it_held() {
    let (template, layout) = claude();
    let original = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"say done"}]}]},"model":"opus"}"#;

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(without_blossom(&written, "claude"), parsed(original));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn line_endings_and_tabs_of_the_file_are_kept() {
    let (template, layout) = claude();
    let original =
        "{\r\n\t\"model\": \"opus\",\r\n\t\"hooks\": {\r\n\t\t\"Stop\": []\r\n\t}\r\n}\r\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with(
        "{\r\n\t\"model\": \"opus\",\r\n\t\"hooks\": {\r\n\t\t\"Stop\": [\r\n\t\t\t{"
    ));
    assert!(!written.replace("\r\n", "").contains('\n'));
    let cleaned = removed(&written, &layout, None).unwrap().unwrap();
    assert_eq!(cleaned, "{\r\n\t\"model\": \"opus\"\r\n}\r\n");
}

#[test]
fn a_large_file_is_handled_whole() {
    let (template, layout) = claude();
    let padding: Vec<String> = (0..20_000)
        .map(|index| format!("\"key{index}\": \"{}\"", "x".repeat(80)))
        .collect();
    let original = format!("{{\n  {}\n}}\n", padding.join(",\n  "));

    let written = installed(&original, &template, &layout).unwrap().unwrap();

    assert_eq!(removed(&written, &layout, None), Ok(Some(original)));
}

#[test]
fn codex_uses_the_same_shape_with_its_own_socket() {
    let template = Template::read(CODEX, &grouped("codex")).unwrap();
    let layout = grouped("codex");

    let written = installed(THEIRS, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(inspect(&written, &claude().0, &claude().1), Hooks::Absent);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(THEIRS.to_owned()))
    );
}

#[test]
fn gemini_keeps_its_named_hooks_and_the_settings_around_them() {
    let layout = grouped("gemini");
    let template = Template::read(GEMINI, &layout).unwrap();
    let original =
        "{\n  \"theme\": \"GitHub\",\n  \"hooksConfig\": {\"notifications\": false}\n}\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert!(written.contains("\"name\": \"blossom\""));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn cursor_hooks_are_flat_and_its_version_is_the_users() {
    let layout = Layout {
        marker: marker("cursor"),
        shape: Shape::Flat,
        format: Format::Json,
    };
    let template = Template::read(CURSOR, &layout).unwrap();
    let original = "{\n  \"version\": 1,\n  \"hooks\": {\n    \"stop\": [\n      {\n        \"command\": \"./audit.sh\"\n      }\n    ]\n  }\n}\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    let stops = parsed(&written)["hooks"]["stop"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(stops[0]["command"], "./audit.sh");
    assert!(
        stops[1]["command"]
            .as_str()
            .unwrap()
            .contains("Blossom/cursor/socket")
    );
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
    assert_eq!(
        installed("", &template, &layout),
        Ok(Some(CURSOR.to_owned()))
    );
}

#[test]
fn copilot_hooks_are_flat_in_a_file_of_their_own_that_keeps_its_version_when_emptied() {
    let layout = Layout {
        marker: marker("copilot"),
        shape: Shape::Flat,
        format: Format::Json,
    };
    let template = Template::read(COPILOT, &layout).unwrap();

    assert_eq!(
        installed("", &template, &layout),
        Ok(Some(COPILOT.to_owned()))
    );
    assert_eq!(inspect(COPILOT, &template, &layout), Hooks::Complete);
    assert_eq!(inspect(COPILOT, &claude().0, &claude().1), Hooks::Absent);
    let emptied = removed(COPILOT, &layout, None).unwrap().unwrap();
    assert_eq!(emptied, "{\n  \"version\": 1\n}\n");
    assert_eq!(inspect(&emptied, &template, &layout), Hooks::Absent);
    assert_eq!(
        installed(&emptied, &template, &layout).unwrap().unwrap(),
        COPILOT
    );
}

#[test]
fn antigravity_hooks_are_one_hook_named_blossom_among_the_hooks_of_the_user() {
    let layout = named("antigravity");
    let template = Template::read(ANTIGRAVITY, &layout).unwrap();
    let original = "{\n  \"my-linter-hook\": {\n    \"PostToolUse\": [\n      {\n        \"matcher\": \"run_command\",\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"./scripts/lint.sh\",\n            \"timeout\": 10\n          }\n        ]\n      }\n    ]\n  },\n  \"reminder\": {\n    \"enabled\": false,\n    \"PreInvocation\": [\n      {\n        \"type\": \"command\",\n        \"command\": \"./scripts/reminder.sh\"\n      }\n    ]\n  }\n}\n";

    assert_eq!(
        installed("", &template, &layout),
        Ok(Some(ANTIGRAVITY.to_owned()))
    );
    assert_eq!(inspect(original, &template, &layout), Hooks::Absent);
    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(installed(&written, &template, &layout), Ok(None));
    assert!(written.starts_with(original.trim_end().trim_end_matches('}').trim_end()));
    assert_eq!(parsed(&written)["blossom"], parsed(ANTIGRAVITY)["blossom"]);
    assert_eq!(inspect(&written, &claude().0, &claude().1), Hooks::Absent);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
    assert_eq!(
        removed(ANTIGRAVITY, &layout, None),
        Ok(Some("{}\n".to_owned()))
    );
}

#[test]
fn antigravity_keeps_what_the_user_put_inside_the_hook_of_blossom() {
    let layout = named("antigravity");
    let template = Template::read(ANTIGRAVITY, &layout).unwrap();
    let mut value = parsed(ANTIGRAVITY);
    let blossom = value["blossom"].as_object_mut().unwrap();
    blossom.insert("enabled".to_owned(), Value::Bool(false));
    blossom["Stop"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"type": "command", "command": "say done"}));
    blossom["PreToolUse"][0]["hooks"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"type": "command", "command": "~/bin/guard"}));
    let edited = serde_json::to_string_pretty(&value).unwrap();

    assert_eq!(inspect(&edited, &template, &layout), Hooks::Outdated);
    let cleaned = parsed(&removed(&edited, &layout, None).unwrap().unwrap());
    assert_eq!(
        cleaned,
        serde_json::json!({"blossom": {
            "PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "~/bin/guard"}]}],
            "Stop": [{"type": "command", "command": "say done"}],
            "enabled": false
        }})
    );
    let repaired = installed(&edited, &template, &layout).unwrap().unwrap();
    assert_eq!(inspect(&repaired, &template, &layout), Hooks::Complete);
}

#[test]
fn antigravity_refuses_a_hook_named_blossom_it_cannot_read() {
    let layout = named("antigravity");
    let template = Template::read(ANTIGRAVITY, &layout).unwrap();

    for text in ["{\"blossom\": []}", "{\"blossom\": {\"Stop\": {}}}"] {
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotUnderstood),
            "{text}"
        );
    }
    assert!(Template::read(COPILOT, &layout).is_none());
    assert!(Template::read(ANTIGRAVITY, &grouped("antigravity")).is_none());
}

#[test]
fn grok_hooks_are_grouped_in_a_file_of_their_own_that_empties_to_an_object() {
    let layout = grouped("grok");
    let template = Template::read(GROK, &layout).unwrap();

    assert_eq!(installed("", &template, &layout), Ok(Some(GROK.to_owned())));
    assert_eq!(inspect(GROK, &template, &layout), Hooks::Complete);
    assert_eq!(inspect(GROK, &claude().0, &claude().1), Hooks::Absent);
    let emptied = removed(GROK, &layout, None).unwrap().unwrap();
    assert_eq!(emptied, "{}\n");
    assert_eq!(inspect(&emptied, &template, &layout), Hooks::Absent);
    assert_eq!(
        installed(&emptied, &template, &layout).unwrap().unwrap(),
        GROK
    );
}

#[test]
fn kiro_hooks_are_a_list_in_a_file_of_their_own_that_keeps_its_version_and_list_when_emptied() {
    let layout = listed("kiro");
    let template = Template::read(KIRO, &layout).unwrap();

    assert_eq!(installed("", &template, &layout), Ok(Some(KIRO.to_owned())));
    assert_eq!(inspect(KIRO, &template, &layout), Hooks::Complete);
    let emptied = removed(KIRO, &layout, None).unwrap().unwrap();
    assert_eq!(emptied, "{\n  \"version\": \"v1\",\n  \"hooks\": []\n}\n");
    assert_eq!(removed(&emptied, &layout, None), Ok(None));
    assert_eq!(inspect(&emptied, &template, &layout), Hooks::Absent);
    assert_eq!(
        installed(&emptied, &template, &layout).unwrap().unwrap(),
        KIRO
    );
    assert_eq!(
        installed("{\"version\": \"v1\"}", &template, &layout)
            .map(|written| written.map(|text| parsed(&text))),
        Ok(Some(parsed(KIRO)))
    );
}

#[test]
fn kiro_hooks_of_the_user_stay_before_those_of_blossom_and_come_back_as_they_were() {
    let layout = listed("kiro");
    let template = Template::read(KIRO, &layout).unwrap();
    let original = r#"{
  "version": "v1",
  "hooks": [
    {
      "name": "Lint on save",
      "trigger": "PostFileSave",
      "matcher": "\\.(ts|tsx)$",
      "action": { "type": "command", "command": "npx eslint --fix" }
    },
    {
      "name": "Review",
      "trigger": "Stop",
      "action": { "type": "agent", "prompt": "Review the changes" }
    }
  ]
}
"#;

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert!(written.starts_with(&original[..original.rfind("\n  ]").unwrap()]));
    let hooks = parsed(&written)["hooks"].as_array().unwrap().clone();
    assert_eq!(hooks.len(), 8);
    assert_eq!(hooks[0]["name"], "Lint on save");
    assert_eq!(hooks[1]["name"], "Review");
    assert_eq!(
        &hooks[2..],
        parsed(KIRO)["hooks"].as_array().unwrap().as_slice()
    );
    assert_eq!(installed(&written, &template, &layout), Ok(None));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
    assert_eq!(inspect(original, &template, &layout), Hooks::Absent);
}

#[test]
fn kiro_hooks_that_changed_are_outdated_those_missing_partial_and_connecting_repairs_them() {
    let layout = listed("kiro");
    let template = Template::read(KIRO, &layout).unwrap();
    let changed = KIRO.replacen("\"timeout\": 65", "\"timeout\": 30", 1);
    let shortened = removed(KIRO, &layout, None)
        .unwrap()
        .unwrap()
        .replace("[]", &format!("[{}]", template_item(KIRO, 0)));

    assert_eq!(inspect(&changed, &template, &layout), Hooks::Outdated);
    assert_eq!(inspect(&shortened, &template, &layout), Hooks::Partial);
    assert_eq!(
        installed(&changed, &template, &layout).unwrap().unwrap(),
        KIRO
    );
    assert_eq!(
        inspect("{\"version\": \"v1\", \"hooks\": {}}", &template, &layout),
        Hooks::LeftAlone(HooksFault::NotUnderstood)
    );
    assert!(Template::read(KIRO, &grouped("kiro")).is_none());
    assert!(Template::read(COPILOT, &listed("copilot")).is_none());
    assert!(Template::read("{\"version\": \"v1\", \"hooks\": []}", &layout).is_none());
}

#[test]
fn zcode_hooks_nest_under_events_turned_on_and_a_file_without_hooks_comes_back_byte_for_byte() {
    let (template, layout) = zcode();
    let original = "{\n  \"model\": \"glm\"\n}\n";

    assert_eq!(
        installed("", &template, &layout),
        Ok(Some(ZCODE.to_owned()))
    );
    assert_eq!(inspect(ZCODE, &template, &layout), Hooks::Complete);
    let written = installed(original, &template, &layout).unwrap().unwrap();
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    let mut expected = parsed(original);
    expected["hooks"] = parsed(ZCODE)["hooks"].clone();
    assert_eq!(parsed(&written), expected);
    assert!(written.starts_with("{\n  \"model\": \"glm\",\n  \"hooks\": {\n    \"enabled\": true,\n    \"events\": {\n      \"UserPromptSubmit\": [\n        {\n"));
    assert_eq!(installed(&written, &template, &layout), Ok(None));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
    assert_eq!(removed(ZCODE, &layout, None), Ok(Some("{}\n".to_owned())));
    assert_eq!(removed(original, &layout, None), Ok(None));
}

#[test]
fn zcode_hooks_of_the_user_and_their_settings_stay_and_the_switch_stays_while_they_need_it() {
    let (template, layout) = zcode();
    let original = r#"{
  "hooks": {
    "enabled": true,
    "timeoutMs": 60000,
    "events": {
      "PreToolUse": [
        {
          "matcher": "Write|Edit",
          "hooks": [
            {
              "type": "process",
              "command": "node",
              "args": ["scripts/check-write.mjs"]
            }
          ]
        }
      ]
    }
  }
}
"#;

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    let events = parsed(&written)["hooks"]["events"].clone();
    assert_eq!(events["PreToolUse"][0]["hooks"][0]["command"], "node");
    assert_eq!(
        events["PreToolUse"][1],
        parsed(ZCODE)["hooks"]["events"]["PreToolUse"][0]
    );
    assert_eq!(parsed(&written)["hooks"]["timeoutMs"], 60000);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn zcode_hooks_without_the_switch_get_it_and_lose_it_only_when_nothing_else_is_left() {
    let (template, layout) = zcode();
    let settings_alone = "{\"hooks\": {\"timeoutMs\": 30000}}";
    let events_alone = "{\"hooks\": {\"events\": {}}}";

    assert_eq!(inspect(settings_alone, &template, &layout), Hooks::Absent);
    let written = installed(settings_alone, &template, &layout)
        .unwrap()
        .unwrap();
    assert_eq!(parsed(&written)["hooks"]["enabled"], true);
    assert_eq!(parsed(&written)["hooks"]["timeoutMs"], 30000);
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    let mut without_switch = parsed(&written);
    without_switch["hooks"]
        .as_object_mut()
        .unwrap()
        .remove("enabled");
    assert_eq!(
        inspect(&without_switch.to_string(), &template, &layout),
        Hooks::Partial
    );
    assert_eq!(
        parsed(&removed(&written, &layout, None).unwrap().unwrap()),
        parsed("{\"hooks\": {\"timeoutMs\": 30000, \"enabled\": true}}")
    );
    let emptied = removed(
        &installed(events_alone, &template, &layout)
            .unwrap()
            .unwrap(),
        &layout,
        None,
    )
    .unwrap()
    .unwrap();
    assert_eq!(parsed(&emptied), parsed("{}"));
}

#[test]
fn zcode_hooks_the_user_turned_off_are_left_alone_and_still_taken_out() {
    let (template, layout) = zcode();
    let turned_off = ZCODE.replacen("\"enabled\": true", "\"enabled\": false", 1);

    assert_eq!(
        inspect(&turned_off, &template, &layout),
        Hooks::LeftAlone(HooksFault::TurnedOff)
    );
    assert_eq!(
        installed("{\"hooks\": {\"enabled\": false}}", &template, &layout),
        Err(HooksFault::TurnedOff)
    );
    assert_eq!(
        parsed(&removed(&turned_off, &layout, None).unwrap().unwrap()),
        parsed("{\"hooks\": {\"enabled\": false}}")
    );
    assert_eq!(
        inspect("{\"hooks\": []}", &template, &layout),
        Hooks::LeftAlone(HooksFault::NotUnderstood)
    );
    assert!(Template::read(CLAUDE, &layout).is_none());
    assert!(Template::read(ZCODE, &grouped("zcode")).is_none());
    assert!(Template::read(&turned_off, &layout).is_none());
}

#[test]
fn a_template_that_holds_a_hook_of_someone_else_is_refused() {
    let layout = grouped("claude");

    assert!(Template::read(THEIRS, &layout).is_none());
    assert!(Template::read("{}", &layout).is_none());
    assert!(Template::read("{\"hooks\": {}}", &layout).is_none());
}

fn claude() -> (Template, Layout) {
    let layout = grouped("claude");
    (Template::read(CLAUDE, &layout).unwrap(), layout)
}

fn zcode() -> (Template, Layout) {
    let layout = Layout {
        marker: marker("zcode"),
        shape: Shape::Nested,
        format: Format::Json,
    };
    (Template::read(ZCODE, &layout).unwrap(), layout)
}

fn grouped(name: &str) -> Layout {
    Layout {
        marker: marker(name),
        shape: Shape::Grouped,
        format: Format::Json,
    }
}

fn named(name: &str) -> Layout {
    Layout {
        marker: marker(name),
        shape: Shape::Named,
        format: Format::Json,
    }
}

fn listed(name: &str) -> Layout {
    Layout {
        marker: marker(name),
        shape: Shape::Listed,
        format: Format::Json,
    }
}

fn template_item(text: &str, index: usize) -> String {
    serde_json::to_string(&parsed(text)["hooks"][index]).unwrap()
}

fn marker(name: &str) -> String {
    format!("--unix-socket \"$HOME/Library/Application Support/Blossom/{name}/socket\"")
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn commands(text: &str, event: &str) -> Vec<String> {
    parsed(text)["hooks"][event]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["hooks"].as_array().unwrap().clone())
        .map(|hook| hook["command"].as_str().unwrap().to_owned())
        .collect()
}

fn without_blossom(text: &str, name: &str) -> Value {
    let mut value = parsed(text);
    let marker = marker(name);
    let Some(events) = value["hooks"].as_object_mut() else {
        return value;
    };
    for groups in events.values_mut() {
        if let Some(groups) = groups.as_array_mut() {
            groups.retain(|group| {
                !group["hooks"].as_array().is_some_and(|hooks| {
                    hooks.iter().all(|hook| {
                        hook["command"]
                            .as_str()
                            .is_some_and(|c| c.contains(&marker))
                    })
                })
            });
        }
    }
    events.retain(|_, groups| groups.as_array().is_none_or(|groups| !groups.is_empty()));
    value
}
