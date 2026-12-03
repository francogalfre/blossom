use serde_json::json;

use super::*;
use crate::envelope::{JsonRpcVersion, Request};
use crate::initialize::AgentManifest;
use crate::message::HostRequest;

#[test]
fn the_host_asks_for_the_changes_of_a_session_since_its_turn_began() {
    let request = Request {
        jsonrpc: JsonRpcVersion::Two,
        id: 7,
        call: HostRequest::ReadChanges(ChangesParameters {
            session_identifier: "aurora".to_owned(),
            since: Some(1_700_000_000_000),
        }),
    };

    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "changes/read",
            "params": { "sessionId": "aurora", "since": 1_700_000_000_000_u64 }
        })
    );
}

#[test]
fn the_answer_names_each_file_with_its_lines_and_a_change_it_does_not_know_is_a_modification() {
    let result: ChangesResult = serde_json::from_value(json!({
        "changes": {
            "files": [
                { "name": "reducer.rs", "change": "modified", "added": 48, "removed": 12 },
                { "name": "logo.png", "change": "added" },
                { "name": "old.rs", "change": "renamed", "removed": 3 }
            ],
            "unlisted": 2,
            "added": 48,
            "removed": 15,
            "commits": 1
        }
    }))
    .unwrap();

    assert_eq!(
        result.changes,
        Some(SessionChanges {
            files: vec![
                ChangedFile {
                    name: "reducer.rs".to_owned(),
                    change: FileChange::Modified,
                    added: Some(48),
                    removed: Some(12),
                },
                ChangedFile {
                    name: "logo.png".to_owned(),
                    change: FileChange::Added,
                    added: None,
                    removed: None,
                },
                ChangedFile {
                    name: "old.rs".to_owned(),
                    change: FileChange::Modified,
                    added: None,
                    removed: Some(3),
                },
            ],
            unlisted: 2,
            added: 48,
            removed: 15,
            commits: Some(1),
        })
    );
    assert_eq!(
        serde_json::from_value::<ChangesResult>(json!({})).unwrap(),
        ChangesResult { changes: None }
    );
}

#[test]
fn an_agent_offers_its_changes_only_with_a_boolean_and_anything_else_offers_nothing() {
    let manifest = |changes| {
        serde_json::from_value::<AgentManifest>(json!({
            "agentId": "aurora",
            "displayName": "Aurora Code",
            "colors": { "background": "#d97757", "foreground": "#ffffff" },
            "changes": changes
        }))
        .unwrap()
        .changes
    };

    assert!(manifest(json!(true)));
    assert!(!manifest(json!(false)));
    assert!(!manifest(json!("yes")));
    assert!(
        !serde_json::from_value::<AgentManifest>(json!({
            "agentId": "aurora",
            "displayName": "Aurora Code",
            "colors": { "background": "#d97757", "foreground": "#ffffff" }
        }))
        .unwrap()
        .changes
    );
}
