mod agent;
mod application;
mod plan;

pub use agent::AgentApplication;
pub use plan::{JumpDevice, JumpPlan, JumpTarget, PaneStep};

use blossom_domain::session::Session;

use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

pub(crate) fn can_jump_to_the_terminal_of(session: &Session) -> bool {
    plan_of(session).is_some()
}

pub(crate) fn agent_application_of(session: &Session) -> Option<AgentApplication> {
    AgentApplication::of(session.terminal.as_deref()?)
}

pub(crate) fn plan_to_jump(event: &Event, state: &NotchState) -> Option<JumpPlan> {
    let Event::IntentReceived(Intent::JumpToTerminal(session_identifier)) = event else {
        return None;
    };
    plan_of(state.session(session_identifier)?)
}

fn plan_of(session: &Session) -> Option<JumpPlan> {
    JumpPlan::of(session.terminal.as_deref()?)
}

#[cfg(test)]
mod tests;
