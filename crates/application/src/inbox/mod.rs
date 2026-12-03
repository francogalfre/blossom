#[cfg(test)]
mod tests;

use std::cmp::Reverse;

use blossom_domain::request::{ContentBody, Request, RequestKind};
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use crate::attention::Attention;
use crate::state::{InboxSubject, NotchState, PendingRequest};

const FORGOTTEN_AFTER_MILLISECONDS: u64 = 30 * 60 * 1000;
const MOST_CHARACTERS_ANSWERED_IN_PLACE: usize = 200;
const MOST_LINES_ANSWERED_IN_PLACE: usize = 4;
const MOST_OPTIONS_ANSWERED_IN_PLACE: usize = 3;
const SEVERAL_ITEMS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxItem {
    pub subject: InboxSubject,
    pub session_identifier: SessionIdentifier,
    pub attention: Attention,
    pub at: EpochMilliseconds,
}

pub fn items(state: &NotchState) -> Vec<InboxItem> {
    let requests = state
        .requests
        .iter()
        .filter(|request| PendingRequest::project(state, request).is_some())
        .filter(|request| !is_put_aside(state, &request.session_identifier))
        .map(|request| InboxItem {
            subject: InboxSubject::Request(request.identifier.clone()),
            session_identifier: request.session_identifier.clone(),
            attention: Attention::NeedsYou,
            at: request.asked_at,
        });
    let sessions = state
        .sessions
        .iter()
        .filter(|session| state.agent_of(session).is_some())
        .filter(|session| session.status != SessionStatus::Working)
        .filter(|session| !state.asks(&session.identifier))
        .filter(|session| !is_forgotten(state, session))
        .filter(|session| !is_put_aside(state, &session.identifier))
        .map(|session| InboxItem {
            subject: InboxSubject::Session(session.identifier.clone()),
            session_identifier: session.identifier.clone(),
            attention: Attention::from(session.status.priority()),
            at: session.since,
        });
    let mut items: Vec<InboxItem> = requests.chain(sessions).collect();
    items.reverse();
    items.sort_by_key(|item| (item.attention, Reverse(item.at)));
    items
}

pub fn holds_several(state: &NotchState) -> bool {
    items(state).len() >= SEVERAL_ITEMS
}

pub fn stays_open(state: &NotchState) -> bool {
    !items(state).is_empty() && (asks(state) || !state.has_panel_opened_by_itself)
}

pub fn asks(state: &NotchState) -> bool {
    items(state)
        .iter()
        .any(|item| matches!(item.subject, InboxSubject::Request(_)))
}

pub fn lists(state: &NotchState, subject: &InboxSubject) -> bool {
    items(state).iter().any(|item| &item.subject == subject)
}

pub fn answers_in_place(request: &Request) -> bool {
    match &request.kind {
        RequestKind::Permission(permission) => {
            let shown = match &permission.content {
                None => Some(permission.description.text()),
                Some(content) => match content.body() {
                    ContentBody::Command(text) if !content.is_cut() => Some(text.clone()),
                    _ => None,
                },
            };
            (2..=MOST_OPTIONS_ANSWERED_IN_PLACE).contains(&permission.options.len())
                && permission
                    .options
                    .iter()
                    .all(|option| !option.takes_note && permission.can_be_chosen(option))
                && !permission.description.is_cut()
                && !permission.description.has_marks()
                && shown.is_some_and(|text| is_short(&text))
        }
        RequestKind::Question(question) => question
            .single_choice()
            .is_some_and(|asked| !asked.takes_text()),
    }
}

fn is_short(text: &str) -> bool {
    text.chars().count() <= MOST_CHARACTERS_ANSWERED_IN_PLACE
        && text.lines().count() <= MOST_LINES_ANSWERED_IN_PLACE
}

fn is_forgotten(state: &NotchState, session: &Session) -> bool {
    session.status.is_finished()
        && state.latest_moment.0.saturating_sub(session.since.0) >= FORGOTTEN_AFTER_MILLISECONDS
}

fn is_put_aside(state: &NotchState, session_identifier: &SessionIdentifier) -> bool {
    state.session(session_identifier).is_some_and(|session| {
        state
            .put_aside
            .iter()
            .any(|aside| aside.covers(state, session))
    })
}
