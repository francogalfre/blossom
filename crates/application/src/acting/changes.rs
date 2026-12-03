use std::collections::HashSet;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::limits::{MOST_OWNED_SESSIONS, MOST_QUEUED_PROMPTS, MOST_REMEMBERED_FOLDERS};
use super::{
    ActingAgent, ActingFailure, ActingIntent, Action, ActionAnswer, ActionIdentifier,
    ActionRequest, Approval, Capabilities, Folder, Prompt, Refusal,
};
use crate::adapter::{Adapter, AdapterIdentifier, AdapterStatus};
use crate::fresh;
use crate::state::NotchState;
use crate::worktree;

pub(crate) fn act(state: &mut NotchState, intent: ActingIntent) {
    state.acting.failure = None;
    match intent {
        ActingIntent::Allow {
            agent_identifier,
            is_allowed,
        } => allow(state, &agent_identifier, is_allowed),
        ActingIntent::Start {
            agent_identifier,
            folder,
            approval,
            prompt,
            worktree_name,
        } => {
            if let Some(prompt) = Prompt::typed(&prompt) {
                match Folder::chosen(&folder) {
                    Some(folder) if worktree::changes::is_chosen(state) => {
                        worktree::changes::make(
                            state,
                            agent_identifier,
                            folder,
                            approval,
                            prompt,
                            &worktree_name,
                        );
                    }
                    chosen => {
                        let started = chosen.ok_or(Refusal::UnusableFolder).and_then(|folder| {
                            start(state, agent_identifier, folder, approval, prompt)
                        });
                        fresh::changes::follow_the_start(state, started);
                    }
                }
            }
        }
        ActingIntent::Reply {
            session_identifier,
            prompt,
        } => {
            if let Some(prompt) = Prompt::typed(&prompt) {
                reply(state, session_identifier, prompt);
            }
        }
        ActingIntent::Unqueue {
            session_identifier,
            prompt,
        } => unqueue(state, &session_identifier, &prompt),
        ActingIntent::Cancel(session_identifier) => cancel(state, session_identifier),
        ActingIntent::Close(session_identifier) => close(state, &session_identifier),
        ActingIntent::Forget(path) => state.acting.folders.retain(|folder| folder.path() != path),
    }
}

pub(crate) fn can_reply(state: &NotchState, session_identifier: &SessionIdentifier) -> bool {
    can_prompt(state, session_identifier)
}

pub(crate) fn can_interrupt(state: &NotchState, session_identifier: &SessionIdentifier) -> bool {
    let is_owned = state.acting.is_owned(session_identifier);
    reachable(state, session_identifier).is_some_and(|(_, capabilities)| {
        capabilities.can_cancel || (is_owned && capabilities.can_start)
    })
}

pub(crate) fn acting_agents(state: &NotchState, adapter: &Adapter) -> Vec<ActingAgent> {
    adapter
        .agent_identifiers
        .iter()
        .filter(|agent_identifier| !state.acting.capabilities_of(agent_identifier).is_none())
        .filter_map(|agent_identifier| {
            let agent = state
                .agents
                .iter()
                .find(|agent| &agent.identifier == agent_identifier)?;
            Some(ActingAgent {
                agent: agent.clone(),
                is_allowed: adapter.acting_agents.contains(agent_identifier),
            })
        })
        .collect()
}

pub(crate) fn declare(
    state: &mut NotchState,
    agent_identifier: AgentIdentifier,
    capabilities: Capabilities,
) {
    if capabilities.is_none() {
        state.acting.capabilities.remove(&agent_identifier);
    } else {
        state
            .acting
            .capabilities
            .insert(agent_identifier, capabilities);
    }
}

pub(crate) fn forget_capabilities(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    let Some(adapter) = state
        .adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
    else {
        return;
    };
    for agent_identifier in &adapter.agent_identifiers {
        state.acting.capabilities.remove(agent_identifier);
    }
}

pub(crate) fn answer(
    state: &mut NotchState,
    action_identifier: ActionIdentifier,
    answer: ActionAnswer,
) {
    let Some(position) = state
        .acting
        .awaited
        .iter()
        .position(|action| action.identifier == action_identifier)
    else {
        return;
    };
    let action = state.acting.awaited.remove(position);
    let request = action.request.clone();
    match (action.request, answer) {
        (
            ActionRequest::Start {
                agent_identifier,
                folder,
                prompt,
                ..
            },
            ActionAnswer::Started(session_identifier),
        ) => {
            if state.session(&session_identifier).is_none() {
                state.acting.failure = Some(ActingFailure {
                    request,
                    refusal: Refusal::Unknown,
                });
                return;
            }
            remember(state, &folder);
            state
                .acting
                .owned
                .insert(session_identifier.clone(), folder);
            if is_allowed(state, &agent_identifier) {
                mint(
                    state,
                    action.adapter_identifier,
                    action.generation,
                    ActionRequest::Prompt {
                        session_identifier,
                        prompt,
                    },
                );
            }
        }
        (
            ActionRequest::Prompt {
                session_identifier, ..
            },
            ActionAnswer::Ended,
        ) => {
            state.acting.cancelling.remove(&session_identifier);
        }
        (refused, ActionAnswer::Refused(refusal)) => {
            if let ActionRequest::Prompt {
                session_identifier, ..
            } = &refused
            {
                state.acting.cancelling.remove(session_identifier);
            }
            state.acting.failure = Some(ActingFailure {
                request: refused,
                refusal,
            });
        }
        _ => {}
    }
}

pub(crate) fn follow(state: &mut NotchState) {
    let known: HashSet<SessionIdentifier> = state
        .sessions
        .iter()
        .chain(&state.dismissed_sessions)
        .map(|session| session.identifier.clone())
        .collect();
    state
        .acting
        .owned
        .retain(|session, _| known.contains(session));
    lose_what_its_adapter_left(state);

    let still_busy: HashSet<SessionIdentifier> = state
        .acting
        .cancelling
        .iter()
        .filter(|session_identifier| {
            state.acting.is_prompting(session_identifier)
                || state
                    .session(session_identifier)
                    .is_some_and(|session| !session.status.is_finished())
        })
        .cloned()
        .collect();
    state.acting.cancelling = still_busy;

    let promptable: HashSet<SessionIdentifier> = state
        .acting
        .queues
        .keys()
        .filter(|session_identifier| can_prompt(state, session_identifier))
        .cloned()
        .collect();
    state.acting.queues.retain(|session_identifier, prompts| {
        !prompts.is_empty() && promptable.contains(session_identifier)
    });
    dispatch(state);
}

fn allow(state: &mut NotchState, agent_identifier: &AgentIdentifier, is_allowed: bool) {
    let can_act = !state.acting.capabilities_of(agent_identifier).is_none();
    let Some(adapter) = state.adapters.iter_mut().find(|adapter| {
        adapter.agent_identifiers.contains(agent_identifier)
            || adapter.acting_agents.contains(agent_identifier)
    }) else {
        return;
    };
    adapter
        .acting_agents
        .retain(|allowed| allowed != agent_identifier);
    if is_allowed && can_act {
        adapter.acting_agents.push(agent_identifier.clone());
    }
}

pub(crate) fn may_start(
    state: &NotchState,
    agent_identifier: &AgentIdentifier,
) -> Result<(AdapterIdentifier, u64), Refusal> {
    let Some(adapter) = state.adapters.iter().find(|adapter| {
        adapter.status == AdapterStatus::Running
            && adapter.agent_identifiers.contains(agent_identifier)
    }) else {
        return Err(Refusal::Unable);
    };
    let starting = state
        .acting
        .awaited
        .iter()
        .filter(|action| matches!(action.request, ActionRequest::Start { .. }))
        .count();
    let has_room = state.acting.owned.len() + starting < MOST_OWNED_SESSIONS;
    if !is_allowed(state, agent_identifier)
        || !state.acting.capabilities_of(agent_identifier).can_start
    {
        return Err(Refusal::Unable);
    }
    if !has_room {
        return Err(Refusal::Crowded);
    }
    Ok((adapter.identifier.clone(), adapter.generation))
}

pub(crate) fn start(
    state: &mut NotchState,
    agent_identifier: AgentIdentifier,
    folder: Folder,
    approval: Approval,
    prompt: Prompt,
) -> Result<ActionIdentifier, Refusal> {
    let (adapter_identifier, generation) = may_start(state, &agent_identifier)?;
    Ok(mint(
        state,
        adapter_identifier,
        generation,
        ActionRequest::Start {
            agent_identifier,
            folder,
            approval,
            prompt,
        },
    ))
}

fn remember(state: &mut NotchState, folder: &Folder) {
    if state.worktrees.holding(folder).is_some() {
        return;
    }
    let folders = &mut state.acting.folders;
    folders.retain(|remembered| remembered != folder);
    folders.insert(0, folder.clone());
    folders.truncate(MOST_REMEMBERED_FOLDERS);
}

fn reply(state: &mut NotchState, session_identifier: SessionIdentifier, prompt: Prompt) {
    if !can_prompt(state, &session_identifier) {
        return;
    }
    let queue = state.acting.queues.entry(session_identifier).or_default();
    if queue.len() < MOST_QUEUED_PROMPTS {
        queue.push(prompt);
    }
}

fn unqueue(state: &mut NotchState, session_identifier: &SessionIdentifier, prompt: &str) {
    let Some(prompts) = state.acting.queues.get_mut(session_identifier) else {
        return;
    };
    if let Some(position) = prompts.iter().position(|queued| queued.text() == prompt) {
        prompts.remove(position);
    }
}

fn cancel(state: &mut NotchState, session_identifier: SessionIdentifier) {
    let is_busy = state.acting.is_prompting(&session_identifier)
        || state
            .session(&session_identifier)
            .is_some_and(|session| !session.status.is_finished());
    if !is_busy
        || !can_interrupt(state, &session_identifier)
        || state.acting.cancelling.contains(&session_identifier)
    {
        return;
    }
    state
        .requests
        .retain(|request| request.session_identifier != session_identifier);
    state.acting.cancelling.insert(session_identifier);
}

fn close(state: &mut NotchState, session_identifier: &SessionIdentifier) {
    let is_closing = state.acting.awaited.iter().any(|action| {
        matches!(&action.request, ActionRequest::Close(closing) if closing == session_identifier)
    });
    let Some((adapter, capabilities)) = reachable(state, session_identifier) else {
        return;
    };
    if is_closing || !capabilities.can_start || !state.acting.is_owned(session_identifier) {
        return;
    }
    let (adapter_identifier, generation) = (adapter.identifier.clone(), adapter.generation);
    state.acting.queues.remove(session_identifier);
    mint(
        state,
        adapter_identifier,
        generation,
        ActionRequest::Close(session_identifier.clone()),
    );
}

fn dispatch(state: &mut NotchState) {
    let ready: Vec<(AdapterIdentifier, u64, SessionIdentifier)> = state
        .sessions
        .iter()
        .filter(|session| session.status.is_finished())
        .filter(|session| !state.acting.queued(&session.identifier).is_empty())
        .filter(|session| !state.acting.is_prompting(&session.identifier))
        .filter(|session| !state.acting.cancelling.contains(&session.identifier))
        .filter_map(|session| {
            reachable(state, &session.identifier).map(|(adapter, _)| {
                (
                    adapter.identifier.clone(),
                    adapter.generation,
                    session.identifier.clone(),
                )
            })
        })
        .collect();
    for (adapter_identifier, generation, session_identifier) in ready {
        let Some(prompts) = state.acting.queues.get_mut(&session_identifier) else {
            continue;
        };
        let prompt = prompts.remove(0);
        if prompts.is_empty() {
            state.acting.queues.remove(&session_identifier);
        }
        mint(
            state,
            adapter_identifier,
            generation,
            ActionRequest::Prompt {
                session_identifier,
                prompt,
            },
        );
    }
}

fn lose_what_its_adapter_left(state: &mut NotchState) {
    let adapters = &state.adapters;
    let (kept, lost): (Vec<Action>, Vec<Action>) = std::mem::take(&mut state.acting.awaited)
        .into_iter()
        .partition(|action| {
            adapters.iter().any(|adapter| {
                adapter.identifier == action.adapter_identifier
                    && adapter.generation == action.generation
                    && adapter.status == AdapterStatus::Running
            })
        });
    state.acting.awaited = kept;
    if let Some(action) = lost.into_iter().last() {
        state.acting.failure = Some(ActingFailure {
            request: action.request,
            refusal: Refusal::Lost,
        });
    }
}

fn can_prompt(state: &NotchState, session_identifier: &SessionIdentifier) -> bool {
    let is_owned = state.acting.is_owned(session_identifier);
    reachable(state, session_identifier).is_some_and(|(_, capabilities)| {
        if is_owned {
            capabilities.can_start
        } else {
            capabilities.can_prompt
        }
    })
}

fn reachable<'state>(
    state: &'state NotchState,
    session_identifier: &SessionIdentifier,
) -> Option<(&'state Adapter, Capabilities)> {
    let session = state.session(session_identifier)?;
    let adapter = state.adapters.iter().find(|adapter| {
        adapter.status == AdapterStatus::Running
            && adapter.session_identifiers.contains(session_identifier)
    })?;
    is_allowed(state, &session.agent_identifier).then(|| {
        (
            adapter,
            state.acting.capabilities_of(&session.agent_identifier),
        )
    })
}

fn is_allowed(state: &NotchState, agent_identifier: &AgentIdentifier) -> bool {
    state
        .adapters
        .iter()
        .any(|adapter| adapter.acting_agents.contains(agent_identifier))
}

fn mint(
    state: &mut NotchState,
    adapter_identifier: AdapterIdentifier,
    generation: u64,
    request: ActionRequest,
) -> ActionIdentifier {
    state.acting.minted_action_count += 1;
    let identifier = ActionIdentifier(state.acting.minted_action_count);
    state.acting.awaited.push(Action {
        identifier,
        adapter_identifier,
        generation,
        request,
    });
    identifier
}
