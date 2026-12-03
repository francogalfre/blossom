use blossom_application::connection::{Hooks, HooksFault};

use super::super::{Format, Layout, Shape, Template, inspect, installed, removed};

const KIMI: &str = r#"[[hooks]]
event = "SessionStart"
command = 'curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/kimi/socket" -d @- http://localhost/start'
timeout = 5

[[hooks]]
event = "PreToolUse"
matcher = ".*"
command = 'curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/kimi/socket" -d @- http://localhost/tool'
timeout = 600
"#;

const VIBE: &str = r#"[[hooks]]
name = "blossom-session-start"
type = "session_start"
command = 'curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/vibe/socket" -d @- http://localhost/start'
timeout = 5

[[hooks]]
name = "blossom-pre-tool"
type = "pre_tool"
match = "re:.*"
command = 'curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/vibe/socket" -d @- http://localhost/tool'
timeout = 600
"#;

const WHALE: &str = r#"[hooks]
enabled = true

[[hooks.hooks]]
name = "blossom-session-start"
event = "session_start"
command = 'curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/whale/socket" -d @- http://localhost/start'
timeout_secs = 5

[[hooks.hooks]]
name = "blossom-tool"
event = "tool_call_before"
command = 'curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/whale/socket" -d @- http://localhost/tool'
timeout_secs = 600
"#;

const KIMI_OF_THE_USER: &str = r#"# my settings
default_model = "kimi" # the fast one

[models.kimi]
provider = "moonshot"
limits = { context = 262144, output = 32768 }

[[hooks]]
event = "PreToolUse"
matcher = "Shell"
command = "~/bin/guard"   # keeps rm away
timeout = 10

[[hooks]]
event = 'Stop'
command = '''say "done"'''

# nothing below is about hooks
[loop_control]
max_steps_per_turn = 100
"#;

#[test]
fn a_missing_or_blank_file_becomes_the_entries_of_blossom_alone_and_empty_again() {
    let (template, layout) = kimi();

    assert_eq!(installed("", &template, &layout), Ok(Some(KIMI.to_owned())));
    assert_eq!(
        installed(" \n\t\r\n", &template, &layout),
        Ok(Some(KIMI.to_owned()))
    );
    assert_eq!(inspect(KIMI, &template, &layout), Hooks::Complete);
    assert_eq!(removed(KIMI, &layout, None), Ok(Some(String::new())));
    assert_eq!(removed("", &layout, None), Ok(None));
}

#[test]
fn the_entries_of_blossom_follow_those_of_the_user_and_nothing_of_theirs_changes() {
    let (template, layout) = kimi();

    let written = installed(KIMI_OF_THE_USER, &template, &layout)
        .unwrap()
        .unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    let (before, after) =
        KIMI_OF_THE_USER.split_at(KIMI_OF_THE_USER.find("\n\n# nothing").unwrap());
    assert!(written.starts_with(before));
    assert!(written.ends_with(after));
    assert!(written[before.len()..].starts_with("\n\n[[hooks]]\nevent = \"SessionStart\""));
    assert_eq!(installed(&written, &template, &layout), Ok(None));
    assert_eq!(
        removed(&written, &layout, Some(&template)),
        Ok(Some(KIMI_OF_THE_USER.to_owned()))
    );
}

#[test]
fn a_file_without_hooks_gets_them_after_its_last_table_and_loses_them_byte_for_byte() {
    let (template, layout) = kimi();
    let original = "default_model = \"kimi\"\n\n[ui]\ntheme = \"dark\"\n# the end\n\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(
        written.starts_with("default_model = \"kimi\"\n\n[ui]\ntheme = \"dark\"\n\n[[hooks]]\n")
    );
    assert!(written.ends_with("timeout = 600\n# the end\n\n"));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn entries_of_blossom_go_after_the_last_entry_of_the_user_even_when_tables_follow() {
    let (template, layout) = vibe();
    let original = "[[hooks]]\nname = \"audit\"\ntype = \"post_tool\"\ncommand = \"audit\"\n\n[hooks.extra]\nnote = 1\n\n[ui]\ntheme = \"dark\"\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with("[[hooks]]\nname = \"audit\"\ntype = \"post_tool\"\ncommand = \"audit\"\n\n[hooks.extra]\nnote = 1\n\n[[hooks]]\nname = \"blossom-session-start\""));
    assert!(written.ends_with("timeout = 600\n\n[ui]\ntheme = \"dark\"\n"));
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn hooks_turned_on_by_blossom_are_turned_back_off_only_with_its_template() {
    let (template, layout) = whale();
    let original = "model = \"deepseek\"\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(written, format!("{original}\n{WHALE}"));
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, Some(&template)),
        Ok(Some(original.to_owned()))
    );
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(
            "model = \"deepseek\"\n\n[hooks]\nenabled = true\n".to_owned()
        ))
    );
}

#[test]
fn a_switch_missing_from_a_table_of_the_user_is_added_there_and_taken_back() {
    let (template, layout) = whale();
    let original = "[hooks]\ndefault_timeout_secs = 30\n\n[ui]\ntheme = \"dark\"\n";

    assert_eq!(inspect(original, &template, &layout), Hooks::Absent);
    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(
        written
            .starts_with("[hooks]\ndefault_timeout_secs = 30\nenabled = true\n\n[[hooks.hooks]]\n")
    );
    assert!(written.ends_with("\n\n[ui]\ntheme = \"dark\"\n"));
    assert_eq!(
        removed(&written, &layout, Some(&template)),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn the_switch_stays_while_hooks_of_the_user_need_it() {
    let (template, layout) = whale();
    let original = "[hooks]\nenabled = true\n\n[[hooks.hooks]]\nevent = \"turn_end\"\ncommand = \"say done\"\ncondition = { type = \"always\" }\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, Some(&template)),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn hooks_the_user_turned_off_are_left_alone() {
    let (template, layout) = whale();
    let original = "[hooks]\nenabled = false\n";

    assert_eq!(
        inspect(original, &template, &layout),
        Hooks::LeftAlone(HooksFault::TurnedOff)
    );
    assert_eq!(
        installed(original, &template, &layout),
        Err(HooksFault::TurnedOff)
    );
    assert_eq!(removed(original, &layout, Some(&template)), Ok(None));
}

#[test]
fn an_edited_entry_of_blossom_is_outdated_and_a_missing_one_partial() {
    let (template, layout) = kimi();
    let written = installed(KIMI_OF_THE_USER, &template, &layout)
        .unwrap()
        .unwrap();
    let edited = written.replacen("timeout = 5\n", "timeout = 9\n", 1);
    let start = written
        .find("\n\n[[hooks]]\nevent = \"PreToolUse\"\nmatcher = \".*\"")
        .unwrap();
    let end = written[start..].find("timeout = 600").unwrap() + start + "timeout = 600".len();
    let partial = format!("{}{}", &written[..start], &written[end..]);

    assert_eq!(inspect(&edited, &template, &layout), Hooks::Outdated);
    assert_eq!(inspect(&partial, &template, &layout), Hooks::Partial);
    let repaired = installed(&edited, &template, &layout).unwrap().unwrap();
    assert_eq!(repaired, written);
    assert_eq!(
        installed(&partial, &template, &layout),
        Ok(Some(written.clone()))
    );
    assert_eq!(
        removed(&edited, &layout, None),
        Ok(Some(KIMI_OF_THE_USER.to_owned()))
    );
}

#[test]
fn an_entry_of_blossom_out_of_its_place_is_outdated_and_moved_back() {
    let (template, layout) = kimi();
    let original = "[[other]]\ncommand = 'x --unix-socket \"$HOME/Library/Application Support/Blossom/kimi/socket\"'\n";

    assert_eq!(inspect(original, &template, &layout), Hooks::Outdated);
    let repaired = installed(original, &template, &layout).unwrap().unwrap();
    assert_eq!(repaired, KIMI);
    assert_eq!(inspect(&repaired, &template, &layout), Hooks::Complete);
}

#[test]
fn a_hook_that_only_mentions_the_socket_is_the_users() {
    let (template, layout) = kimi();
    let original = "[[hooks]]\nevent = \"Stop\"\ncommand = 'test -S \"$HOME/Library/Application Support/Blossom/kimi/socket\" && say blossom'\n";

    assert_eq!(inspect(original, &template, &layout), Hooks::Absent);
    assert_eq!(removed(original, &layout, None), Ok(None));
    let written = installed(original, &template, &layout).unwrap().unwrap();
    assert!(written.starts_with(original.trim_end()));
}

#[test]
fn a_file_that_is_not_toml_is_left_alone() {
    let (template, layout) = kimi();
    for text in [
        "model = ",
        "[[hooks]]\nevent = \"Stop\"\nevent = \"Stop\"\n",
        "a = 1\na = 2\n",
        "[ui]\n[ui]\n",
        "// comment\n",
        "{\"hooks\": []}",
    ] {
        assert_eq!(
            inspect(text, &template, &layout),
            Hooks::LeftAlone(HooksFault::NotToml),
            "{text}"
        );
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotToml)
        );
        assert_eq!(removed(text, &layout, None), Err(HooksFault::NotToml));
    }
}

#[test]
fn a_shape_blossom_does_not_know_is_left_alone() {
    let (template, layout) = kimi();
    let ours = "{ event = \"Stop\", command = 'x --unix-socket \"$HOME/Library/Application Support/Blossom/kimi/socket\"' }";
    for text in [
        "hooks = []\n",
        "hooks = [{ event = \"Stop\", command = \"say\" }]\n",
        "[hooks]\nevent = \"Stop\"\n",
        "hooks = \"none\"\n",
    ] {
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotUnderstood),
            "{text}"
        );
        assert_eq!(
            inspect(text, &template, &layout),
            Hooks::LeftAlone(HooksFault::NotUnderstood),
            "{text}"
        );
    }
    assert_eq!(
        removed(&format!("hooks = [{ours}]\n"), &layout, None),
        Err(HooksFault::NotUnderstood)
    );
    let (template, layout) = whale();
    assert_eq!(
        installed("hooks = { enabled = true }\n", &template, &layout),
        Err(HooksFault::NotUnderstood)
    );
    assert_eq!(
        installed("hooks.default_timeout_secs = 30\n", &template, &layout),
        Err(HooksFault::NotUnderstood)
    );
}

#[test]
fn a_byte_order_mark_and_windows_line_endings_are_kept() {
    let (template, layout) = kimi();
    let original = "\u{feff}# mine\r\n[[hooks]]\r\nevent = \"Stop\"\r\ncommand = \"say\"\r\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with("\u{feff}# mine\r\n[[hooks]]\r\nevent = \"Stop\"\r\ncommand = \"say\"\r\n\r\n[[hooks]]\r\nevent = \"SessionStart\"\r\n"));
    assert!(!written.replace("\r\n", "").contains('\n'));
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn comments_inside_and_around_the_entries_of_blossom_survive() {
    let (template, layout) = kimi();
    let written = installed(KIMI_OF_THE_USER, &template, &layout)
        .unwrap()
        .unwrap();
    let commented = written.replacen(
        "\n\n[[hooks]]\nevent = \"SessionStart\"",
        "\n# my note before blossom\n\n[[hooks]]\nevent = \"SessionStart\"",
        1,
    );

    let cleaned = removed(&commented, &layout, None).unwrap().unwrap();

    assert_eq!(
        cleaned,
        KIMI_OF_THE_USER.replacen(
            "command = '''say \"done\"'''\n",
            "command = '''say \"done\"'''\n# my note before blossom\n",
            1
        )
    );
}

#[test]
fn a_large_file_is_handled_whole() {
    let (template, layout) = kimi();
    let original: String = (0..5_000)
        .map(|index| format!("[[hooks]]\nevent = \"Stop\"\ncommand = \"say {index}\"\n\n"))
        .collect();

    let written = installed(&original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(removed(&written, &layout, None), Ok(Some(original.clone())));
}

#[test]
fn a_template_that_holds_anything_but_entries_of_blossom_is_refused() {
    let layout = layout("kimi");
    for text in [
        "[[hooks]]\nevent = \"Stop\"\ncommand = \"say\"\n",
        "model = \"x\"\n[[hooks]]\ncommand = '--unix-socket \"$HOME/Library/Application Support/Blossom/kimi/socket\"'\n",
        "[hooks]\nenabled = true\n",
        "",
        "[[hooks",
    ] {
        assert!(Template::read(text, &layout).is_none(), "{text}");
    }
}

#[test]
fn the_templates_of_the_agents_that_keep_their_hooks_in_toml_are_read_and_written_whole() {
    for (name, text) in [
        (
            "kimi",
            include_str!("../../../../../../adapters/kimi/hooks.toml"),
        ),
        (
            "vibe",
            include_str!("../../../../../../adapters/vibe/hooks.toml"),
        ),
    ] {
        let layout = layout(name);
        let template = Template::read(text, &layout).unwrap();

        assert_eq!(installed("", &template, &layout), Ok(Some(text.to_owned())));
        assert_eq!(inspect(text, &template, &layout), Hooks::Complete);
        assert_eq!(removed(text, &layout, None), Ok(Some(String::new())));
    }
}

#[test]
fn the_template_of_codewhale_turns_its_hooks_on_and_takes_the_switch_back_only_with_itself() {
    let text = include_str!("../../../../../../adapters/codewhale/hooks.toml");
    let layout = layout("codewhale");
    let template = Template::read(text, &layout).unwrap();
    let theirs = "model = \"deepseek-v4-pro\"\n";

    assert_eq!(installed("", &template, &layout), Ok(Some(text.to_owned())));
    assert_eq!(inspect(text, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(text, &layout, Some(&template)),
        Ok(Some(String::new()))
    );
    assert_eq!(
        removed(text, &layout, None),
        Ok(Some("[hooks]\nenabled = true\n".to_owned()))
    );
    let written = installed(theirs, &template, &layout).unwrap().unwrap();
    assert_eq!(written, format!("{theirs}\n{text}"));
    assert_eq!(
        removed(&written, &layout, Some(&template)),
        Ok(Some(theirs.to_owned()))
    );
    for turned_off in [
        "[hooks]\nenabled = false\n",
        "[hooks]\nenabled = false\ndefault_timeout_secs = 5\n\n[[hooks.hooks]]\nevent = \"turn_end\"\ncommand = \"say done\"\n",
    ] {
        assert_eq!(
            inspect(turned_off, &template, &layout),
            Hooks::LeftAlone(HooksFault::TurnedOff)
        );
        assert_eq!(
            installed(turned_off, &template, &layout),
            Err(HooksFault::TurnedOff)
        );
    }
    let timed = "[hooks]\ndefault_timeout_secs = 5\n";
    let written = installed(timed, &template, &layout).unwrap().unwrap();
    assert!(
        written
            .starts_with("[hooks]\ndefault_timeout_secs = 5\nenabled = true\n\n[[hooks.hooks]]\n")
    );
    assert_eq!(
        removed(&written, &layout, Some(&template)),
        Ok(Some(timed.to_owned()))
    );
}

fn kimi() -> (Template, Layout) {
    let layout = layout("kimi");
    (Template::read(KIMI, &layout).unwrap(), layout)
}

fn vibe() -> (Template, Layout) {
    let layout = layout("vibe");
    (Template::read(VIBE, &layout).unwrap(), layout)
}

fn whale() -> (Template, Layout) {
    let layout = layout("whale");
    (Template::read(WHALE, &layout).unwrap(), layout)
}

fn layout(name: &str) -> Layout {
    Layout {
        marker: format!(
            "--unix-socket \"$HOME/Library/Application Support/Blossom/{name}/socket\""
        ),
        shape: Shape::Flat,
        format: Format::Toml,
    }
}
