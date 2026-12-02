use blossom_domain::request::{Answer, OptionIdentifier, Request, RequestIdentifier};

use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Selected(OptionIdentifier),
    Noted {
        option_identifier: OptionIdentifier,
        note: String,
    },
    Answered(Vec<Answer>),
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
        Event::IntentReceived(Intent::ResolveRequestWithNote {
            request_identifier,
            option_identifier,
            note,
        }) if *request_identifier == request.identifier => Outcome::Noted {
            option_identifier: option_identifier.clone(),
            note: note.clone(),
        },
        Event::IntentReceived(Intent::AnswerQuestions {
            request_identifier,
            answers,
        }) if *request_identifier == request.identifier => Outcome::Answered(answers.clone()),
        _ => Outcome::Cancelled,
    }
}
