use blossom_domain::request::{PermissionOptionIdentifier, Request, RequestIdentifier};

use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Selected(PermissionOptionIdentifier),
    Cancelled,
}

pub fn outcomes(
    previously_pending: &[Request],
    event: &Event,
    state: &NotchState,
) -> Vec<(RequestIdentifier, Outcome)> {
    let raised = match event {
        Event::RequestRaised(request) => Some(request),
        _ => None,
    };
    previously_pending
        .iter()
        .chain(raised)
        .filter(|request| !state.is_pending(&request.identifier))
        .map(|request| (request.identifier.clone(), outcome(request, event)))
        .collect()
}

fn outcome(request: &Request, event: &Event) -> Outcome {
    match event {
        Event::IntentReceived(Intent::ResolveRequest {
            request_identifier,
            option_identifier,
        }) if *request_identifier == request.identifier => {
            Outcome::Selected(option_identifier.clone())
        }
        _ => Outcome::Cancelled,
    }
}
