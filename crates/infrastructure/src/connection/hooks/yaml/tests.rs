use blossom_application::connection::{Hooks, HooksFault};

use super::super::{Format, Layout, Shape, Template, inspect, installed, removed};

const HERMES: &str = r#"hooks:
  on_session_start:
    - command: 'sh -c ''curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/hermes/socket" -d @- http://localhost/start'''
      timeout: 5
  pre_tool_call:
    - matcher: ".*"
      command: 'sh -c ''curl -s --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/hermes/socket" -d @- http://localhost/tool'''
      timeout: 300
"#;

const HERMES_OF_THE_USER: &str = r#"# hermes settings
model:
  default: "anthropic/claude-sonnet"   # the usual one
  provider: openrouter

hooks:
  pre_tool_call:
    - matcher: "terminal"
      command: "~/.hermes/agent-hooks/block-rm-rf.sh"
      timeout: 10

  # tell me when it is done
  on_session_end:
  - command: say done

hooks_auto_accept: false
toolsets: [web, terminal]
"#;

#[test]
fn a_missing_or_blank_file_becomes_the_hooks_of_blossom_alone_and_empty_again() {
    let (template, layout) = hermes();

    assert_eq!(
        installed("", &template, &layout),
        Ok(Some(HERMES.to_owned()))
    );
    assert_eq!(
        installed("\n  \n", &template, &layout),
        Ok(Some(HERMES.to_owned()))
    );
    assert_eq!(inspect(HERMES, &template, &layout), Hooks::Complete);
    assert_eq!(removed(HERMES, &layout, None), Ok(Some(String::new())));
}

#[test]
fn the_hooks_of_blossom_join_those_of_the_user_and_nothing_of_theirs_changes() {
    let (template, layout) = hermes();

    let written = installed(HERMES_OF_THE_USER, &template, &layout)
        .unwrap()
        .unwrap();

    assert_eq!(
        written,
        HERMES_OF_THE_USER
            .replacen(
                "      timeout: 10\n",
                "      timeout: 10\n    - matcher: \".*\"\n      command: 'sh -c ''curl -s --max-time 1 --unix-socket \"$HOME/Library/Application Support/Blossom/hermes/socket\" -d @- http://localhost/tool'''\n      timeout: 300\n",
                1
            )
            .replacen(
                "  - command: say done\n",
                "  - command: say done\n  on_session_start:\n    - command: 'sh -c ''curl -s --max-time 1 --unix-socket \"$HOME/Library/Application Support/Blossom/hermes/socket\" -d @- http://localhost/start'''\n      timeout: 5\n",
                1
            )
    );
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(installed(&written, &template, &layout), Ok(None));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(HERMES_OF_THE_USER.to_owned()))
    );
}

#[test]
fn a_file_without_hooks_gets_them_after_its_last_key_and_loses_them_byte_for_byte() {
    let (template, layout) = hermes();
    let original = "---\nmodel:\n    default: x\n# the end\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(
        written,
        format!("---\nmodel:\n    default: x\n{HERMES}# the end\n")
    );
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn a_file_of_comments_alone_keeps_them_before_the_hooks() {
    let (template, layout) = hermes();
    let original = "# nothing yet\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert_eq!(
        written,
        format!("# nothing yet\n{}", HERMES.trim_end()) + "\n"
    );
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn an_empty_hooks_key_is_filled_and_taken_out_with_them() {
    let (template, layout) = hermes();
    let original = "hooks:\nmodel: x\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with("hooks:\n  on_session_start:\n    - command: "));
    assert!(written.ends_with("      timeout: 300\nmodel: x\n"));
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some("model: x\n".to_owned()))
    );
}

#[test]
fn anchors_and_aliases_of_the_user_survive_and_an_anchored_list_is_left_alone() {
    let (template, layout) = hermes();
    let original = "defaults: &limits\n  timeout: 10\nhooks:\n  post_tool_call:\n    - command: audit\n      <<: *limits\nother: *limits\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with(original.trim_end_matches("other: *limits\n")));
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
    let anchored = "hooks:\n  pre_tool_call: &shared\n    - command: audit\nother: *shared\n";
    assert_eq!(
        installed(anchored, &template, &layout),
        Err(HooksFault::NotUnderstood)
    );
    assert_eq!(
        inspect(anchored, &template, &layout),
        Hooks::LeftAlone(HooksFault::NotUnderstood)
    );
}

#[test]
fn a_hook_of_blossom_an_alias_points_to_is_not_taken_out() {
    let (template, layout) = hermes();
    let written = installed("model: x\n", &template, &layout)
        .unwrap()
        .unwrap();
    let pointed = written.replacen("    - command: 'sh", "    - &start\n      command: 'sh", 1)
        + "copy: *start\n";

    assert_eq!(
        removed(&pointed, &layout, None),
        Err(HooksFault::NotUnderstood)
    );
    assert_eq!(
        inspect(&pointed, &template, &layout),
        Hooks::LeftAlone(HooksFault::NotUnderstood)
    );
}

#[test]
fn indentless_lists_and_wide_indentation_are_followed() {
    let (template, layout) = hermes();
    let original = "hooks:\n    pre_tool_call:\n    - command: guard\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with(
        "hooks:\n    pre_tool_call:\n    - command: guard\n    - matcher: \".*\"\n      command: "
    ));
    assert!(written.contains("\n    on_session_start:\n      - command: 'sh"));
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn an_edited_hook_of_blossom_is_outdated_and_a_missing_one_partial() {
    let (template, layout) = hermes();
    let written = installed(HERMES_OF_THE_USER, &template, &layout)
        .unwrap()
        .unwrap();
    let edited = written.replacen("timeout: 300", "timeout: 60", 1);
    let partial = written.replacen(
        "  on_session_start:\n    - command: 'sh -c ''curl -s --max-time 1 --unix-socket \"$HOME/Library/Application Support/Blossom/hermes/socket\" -d @- http://localhost/start'''\n      timeout: 5\n",
        "",
        1,
    );

    assert_eq!(inspect(&edited, &template, &layout), Hooks::Outdated);
    assert_eq!(inspect(&partial, &template, &layout), Hooks::Partial);
    assert_eq!(
        installed(&partial, &template, &layout),
        Ok(Some(written.clone()))
    );
    assert_eq!(
        installed(&edited, &template, &layout),
        Ok(Some(written.clone()))
    );
    assert_eq!(
        removed(&edited, &layout, None),
        Ok(Some(HERMES_OF_THE_USER.to_owned()))
    );
}

#[test]
fn a_hook_that_only_mentions_the_socket_is_the_users() {
    let (template, layout) = hermes();
    let original = "hooks:\n  on_session_start:\n    - command: 'test -S \"$HOME/Library/Application Support/Blossom/hermes/socket\"'\n";

    assert_eq!(inspect(original, &template, &layout), Hooks::Absent);
    assert_eq!(removed(original, &layout, None), Ok(None));
    let written = installed(original, &template, &layout).unwrap().unwrap();
    assert!(written.starts_with(original));
}

#[test]
fn a_file_that_is_not_yaml_is_left_alone() {
    let (template, layout) = hermes();
    for text in ["hooks: [", "a: 'open\n", "a: \"open\n", "a: b: c\n"] {
        assert_eq!(
            inspect(text, &template, &layout),
            Hooks::LeftAlone(HooksFault::NotYaml),
            "{text}"
        );
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotYaml)
        );
        assert_eq!(removed(text, &layout, None), Err(HooksFault::NotYaml));
    }
}

#[test]
fn a_shape_blossom_does_not_know_is_left_alone() {
    let (template, layout) = hermes();
    for text in [
        "- a\n- b\n",
        "just text\n",
        "hooks: 3\n",
        "hooks:\n  pre_tool_call: run\n",
        "hooks: {pre_tool_call: []}\n",
        "hooks:\n  pre_tool_call: []\n",
        "hooks:\n  pre_tool_call: ~\n",
        "base: &base\n  x: []\nhooks:\n  <<: *base\n",
        "model: x\nmodel: y\n",
        "a: 1\n---\nb: 2\n",
        "!!map\nhooks:\n  x: []\n",
    ] {
        assert_eq!(
            installed(text, &template, &layout),
            Err(HooksFault::NotUnderstood),
            "{text}"
        );
    }
}

#[test]
fn a_byte_order_mark_and_windows_line_endings_are_kept() {
    let (template, layout) = hermes();
    let original = "\u{feff}model: x\r\nhooks:\r\n  pre_tool_call:\r\n    - command: guard\r\n";

    let written = installed(original, &template, &layout).unwrap().unwrap();

    assert!(written.starts_with("\u{feff}model: x\r\nhooks:\r\n  pre_tool_call:\r\n    - command: guard\r\n    - matcher: \".*\"\r\n"));
    assert!(!written.replace("\r\n", "").contains('\n'));
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(original.to_owned()))
    );
}

#[test]
fn a_large_file_is_handled_whole() {
    let (template, layout) = hermes();
    let entries: String = (0..5_000)
        .map(|index| format!("    - command: say {index}\n      timeout: 1\n"))
        .collect();
    let original = format!("hooks:\n  pre_tool_call:\n{entries}");

    let written = installed(&original, &template, &layout).unwrap().unwrap();

    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert_eq!(removed(&written, &layout, None), Ok(Some(original.clone())));
}

#[test]
fn a_template_that_holds_anything_but_hooks_of_blossom_is_refused() {
    let layout = layout();
    for text in [
        "hooks:\n  stop:\n    - command: say\n",
        "model: x\n",
        "hooks:\n  stop: [{command: '--unix-socket \"$HOME/Library/Application Support/Blossom/hermes/socket\"'}]\n",
        "",
        "hooks: [",
    ] {
        assert!(Template::read(text, &layout).is_none(), "{text}");
    }
}

#[test]
fn the_template_of_hermes_is_read_and_written_whole_and_joins_a_file_as_hermes_writes_it() {
    let text = include_str!("../../../../../../adapters/hermes/hooks.yaml");
    let layout = layout();
    let template = Template::read(text, &layout).unwrap();
    let theirs = "_config_version: 23\nmodel:\n  default: anthropic/claude-sonnet-4.6\nhooks:\n  post_tool_call:\n    - matcher: write_file|patch\n      command: ~/.hermes/agent-hooks/auto-format.sh\n  outbound:\n    - name: ci-notify\n      url: https://ci.example.com/hermes-events\n      events:\n        - on_session_end\nhooks_auto_accept: false\n";

    assert_eq!(installed("", &template, &layout), Ok(Some(text.to_owned())));
    assert_eq!(inspect(text, &template, &layout), Hooks::Complete);
    assert_eq!(removed(text, &layout, None), Ok(Some(String::new())));
    let written = installed(theirs, &template, &layout).unwrap().unwrap();
    assert_eq!(inspect(&written, &template, &layout), Hooks::Complete);
    assert!(written.contains(
        "      command: ~/.hermes/agent-hooks/auto-format.sh\n    - command: '/bin/sh -c ''"
    ));
    assert!(
        written
            .contains("        - on_session_end\n  pre_llm_call:\n    - command: '/bin/sh -c ''")
    );
    assert!(written.ends_with("2>&1'''\nhooks_auto_accept: false\n"));
    assert_eq!(written.matches("Blossom/hermes/socket").count(), 9);
    assert_eq!(
        removed(&written, &layout, None),
        Ok(Some(theirs.to_owned()))
    );
}

fn hermes() -> (Template, Layout) {
    let layout = layout();
    (Template::read(HERMES, &layout).unwrap(), layout)
}

fn layout() -> Layout {
    Layout {
        marker: "--unix-socket \"$HOME/Library/Application Support/Blossom/hermes/socket\""
            .to_owned(),
        shape: Shape::Flat,
        format: Format::Yaml,
    }
}
