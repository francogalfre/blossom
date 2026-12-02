use blossom_domain::session::SessionIdentifier;

use super::{Action, ActionRequest, SessionCall};
use crate::adapter::AdapterIdentifier;
use crate::state::NotchState;

pub fn session_calls(
    previous: &NotchState,
    current: &NotchState,
) -> Vec<(AdapterIdentifier, SessionCall)> {
    let cancellations = current
        .acting
        .cancelling
        .iter()
        .filter(|session_identifier| !previous.acting.cancelling.contains(session_identifier))
        .filter_map(|session_identifier| {
            let adapter = current
                .adapters
                .iter()
                .find(|adapter| adapter.session_identifiers.contains(session_identifier))?;
            Some((
                adapter.identifier.clone(),
                SessionCall::Cancel {
                    session_identifier: local(&adapter.identifier, &session_identifier.0),
                },
            ))
        });
    let sent = current
        .acting
        .awaited
        .iter()
        .filter(|action| {
            !previous
                .acting
                .awaited
                .iter()
                .any(|before| before.identifier == action.identifier)
        })
        .map(|action| (action.adapter_identifier.clone(), call(action)));
    cancellations.chain(sent).collect()
}

fn call(action: &Action) -> SessionCall {
    let adapter_identifier = &action.adapter_identifier;
    let session =
        |session_identifier: &SessionIdentifier| local(adapter_identifier, &session_identifier.0);
    match &action.request {
        ActionRequest::Start {
            agent_identifier,
            folder,
            approval,
            ..
        } => SessionCall::Start {
            action_identifier: action.identifier,
            agent_identifier: local(adapter_identifier, &agent_identifier.0),
            folder: folder.clone(),
            approval: *approval,
        },
        ActionRequest::Prompt {
            session_identifier,
            prompt,
        } => SessionCall::Prompt {
            action_identifier: action.identifier,
            session_identifier: session(session_identifier),
            prompt: prompt.clone(),
        },
        ActionRequest::Close(session_identifier) => SessionCall::Close {
            action_identifier: action.identifier,
            session_identifier: session(session_identifier),
        },
    }
}

fn local(adapter_identifier: &AdapterIdentifier, identifier: &str) -> String {
    identifier
        .strip_prefix(&adapter_identifier.0)
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(identifier)
        .to_owned()
}
