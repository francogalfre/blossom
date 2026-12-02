use serde_json::json;

use super::*;
use crate::envelope::{Failure, JsonRpcVersion, Notification, Request, Response};
use crate::initialize::AgentManifest;
use crate::message::{HostNotification, HostRequest};

#[test]
fn a_new_session_names_the_agent_its_folder_and_how_it_asks() {
    let request = Request {
        jsonrpc: JsonRpcVersion::Two,
        id: 1,
        call: HostRequest::NewSession(NewSessionParameters {
            agent_identifier: "aurora".to_owned(),
            folder: "/Users/you/blossom".to_owned(),
            approval: Approval::AskBeforeCommands,
        }),
    };

    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "session/new",
            "params": {
                "agentId": "aurora",
                "cwd": "/Users/you/blossom",
                "approval": "ask_before_commands"
            }
        })
    );
}

#[test]
fn a_prompt_carries_its_text_as_a_block_of_the_agent_client_protocol() {
    let request = Request {
        jsonrpc: JsonRpcVersion::Two,
        id: 2,
        call: HostRequest::Prompt(PromptParameters {
            session_identifier: "aurora-1".to_owned(),
            prompt: vec![ContentBlock::Text {
                text: "Run the tests".to_owned(),
            }],
        }),
    };

    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "session/prompt",
            "params": {
                "sessionId": "aurora-1",
                "prompt": [{ "type": "text", "text": "Run the tests" }]
            }
        })
    );
}

#[test]
fn a_cancellation_is_a_notification_and_a_closing_a_request() {
    let target = || SessionTarget {
        session_identifier: "aurora-1".to_owned(),
    };
    let cancellation = Notification {
        jsonrpc: JsonRpcVersion::Two,
        call: HostNotification::Cancel(target()),
    };
    let closing = Request {
        jsonrpc: JsonRpcVersion::Two,
        id: 3,
        call: HostRequest::CloseSession(target()),
    };

    assert_eq!(
        serde_json::to_value(&cancellation).unwrap(),
        json!({ "jsonrpc": "2.0", "method": "session/cancel", "params": { "sessionId": "aurora-1" } })
    );
    assert_eq!(
        serde_json::to_value(&closing).unwrap(),
        json!({ "jsonrpc": "2.0", "id": 3, "method": "session/close", "params": { "sessionId": "aurora-1" } })
    );
}

#[test]
fn the_answers_of_an_adapter_read_as_the_agent_client_protocol_writes_them() {
    let created: Response<NewSessionResult> = serde_json::from_value(
        json!({ "jsonrpc": "2.0", "id": 1, "result": { "sessionId": "aurora-1" } }),
    )
    .unwrap();
    let ended: Response<PromptResult> = serde_json::from_value(
        json!({ "jsonrpc": "2.0", "id": 2, "result": { "stopReason": "cancelled" } }),
    )
    .unwrap();
    let closed: Response<CloseSessionResult> =
        serde_json::from_value(json!({ "jsonrpc": "2.0", "id": 3, "result": {} })).unwrap();
    let failed: Failure = serde_json::from_value(json!({
        "jsonrpc": "2.0",
        "id": 2,
        "error": { "code": -32010, "message": "The terminal holds the session" }
    }))
    .unwrap();

    assert_eq!(created.result.session_identifier, "aurora-1");
    assert_eq!(ended.result.stop_reason, StopReason::Cancelled);
    assert_eq!(closed.id, 3);
    assert_eq!(SessionRefusal::of(failed.error.code), SessionRefusal::Held);
    assert_eq!(SessionRefusal::of(-32002), SessionRefusal::Unknown);
    assert_eq!(SessionRefusal::of(-32601), SessionRefusal::Unable);
    assert_eq!(SessionRefusal::of(-32603), SessionRefusal::Other);
}

#[test]
fn an_agent_declares_each_capability_apart_and_none_by_default() {
    let agent = |capabilities: serde_json::Value| -> AgentManifest {
        let mut manifest = json!({
            "agentId": "aurora",
            "displayName": "Aurora",
            "colors": { "background": "#000000", "foreground": "#ffffff" }
        });
        if !capabilities.is_null() {
            manifest["capabilities"] = capabilities;
        }
        serde_json::from_value(manifest).unwrap()
    };

    assert_eq!(
        agent(json!(null)).capabilities,
        AgentCapabilities::default()
    );
    assert_eq!(
        agent(json!({ "start": true, "cancel": true, "later": {} })).capabilities,
        AgentCapabilities {
            start: true,
            prompt: false,
            cancel: true,
        }
    );
    assert!(agent(json!({ "prompt": "yes" })).capabilities.is_none());
    assert!(agent(json!("all")).capabilities.is_none());
    assert!(
        serde_json::to_value(agent(json!(null)))
            .unwrap()
            .get("capabilities")
            .is_none()
    );
}
