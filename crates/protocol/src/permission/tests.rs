use serde_json::json;

use super::*;
use crate::acting::ContentBlock;

#[test]
fn a_tool_call_carries_the_kind_and_the_content_of_the_agent_client_protocol() {
    let call: ToolCall = serde_json::from_value(json!({
        "toolCallId": "edit-1",
        "title": "Edit main.rs",
        "kind": "edit",
        "content": [
            { "type": "diff", "path": "/Users/you/blossom/main.rs", "oldText": "a", "newText": "b" },
            { "type": "diff", "path": "/Users/you/blossom/new.rs", "oldText": null, "newText": "c" },
            { "type": "content", "content": { "type": "text", "text": "cargo test" } }
        ]
    }))
    .unwrap();

    assert_eq!(call.kind, Some(ToolKind::Edit));
    assert_eq!(
        call.content,
        vec![
            ToolCallContent::Diff {
                path: "/Users/you/blossom/main.rs".to_owned(),
                old_text: Some("a".to_owned()),
                new_text: "b".to_owned(),
            },
            ToolCallContent::Diff {
                path: "/Users/you/blossom/new.rs".to_owned(),
                old_text: None,
                new_text: "c".to_owned(),
            },
            ToolCallContent::Content {
                content: ContentBlock::Text {
                    text: "cargo test".to_owned()
                },
            },
        ]
    );
}

#[test]
fn content_and_a_kind_the_host_cannot_read_are_dropped_and_the_call_stays() {
    for (kind, content) in [
        (
            json!("rewind"),
            json!([{ "type": "terminal", "terminalId": "t-1" }]),
        ),
        (json!(7), json!("a text")),
        (
            json!(null),
            json!([{ "type": "content", "content": { "type": "image" } }]),
        ),
        (json!("switch_mode"), json!([{ "type": "diff", "path": 3 }])),
    ] {
        let call: ToolCall = serde_json::from_value(json!({
            "toolCallId": "call-1",
            "title": "Run it",
            "kind": kind,
            "content": content
        }))
        .unwrap();

        assert_eq!(call.title, "Run it");
        assert!(call.content.is_empty(), "{content}");
    }
}

#[test]
fn a_call_without_kind_or_content_reads_and_writes_as_before() {
    let call: ToolCall =
        serde_json::from_value(json!({ "toolCallId": "call-1", "title": "rm -rf build" })).unwrap();

    assert_eq!(call.kind, None);
    assert_eq!(
        serde_json::to_value(&call).unwrap(),
        json!({ "toolCallId": "call-1", "title": "rm -rf build" })
    );
}

#[test]
fn an_option_may_take_a_note_and_the_outcome_carries_it() {
    let option: PermissionOption = serde_json::from_value(json!({
        "optionId": "reject",
        "name": "Keep planning",
        "kind": "reject_once",
        "takesNote": true
    }))
    .unwrap();
    let outcome = PermissionOutcome::Selected {
        option_identifier: "reject".to_owned(),
        note: Some("Keep the tests in Rust".to_owned()),
    };

    assert!(option.takes_note);
    assert_eq!(
        serde_json::to_value(&outcome).unwrap(),
        json!({ "outcome": "selected", "optionId": "reject", "note": "Keep the tests in Rust" })
    );
    assert_eq!(
        serde_json::to_value(PermissionOutcome::Selected {
            option_identifier: "allow".to_owned(),
            note: None,
        })
        .unwrap(),
        json!({ "outcome": "selected", "optionId": "allow" })
    );
}
