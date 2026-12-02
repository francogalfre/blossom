use super::{
    AgentConnection, ConnectionIntent, ConnectionReport, ConnectionState, Hooks, IncludedAdapter,
    RepositoryListing, Work,
};
use crate::adapter::changes::{exclude, include};
use crate::state::{IntroductionStep, NotchState};

const MOST_REPOSITORIES: usize = 200;

pub(crate) fn manage(state: &mut NotchState, intent: &ConnectionIntent) {
    match intent {
        ConnectionIntent::Inspect => {}
        ConnectionIntent::Mark { adapter, is_marked } => {
            if state.introduction == Some(IntroductionStep::Agents) && adapter.is_an_agent() {
                if *is_marked {
                    state.connections.unmarked.remove(adapter);
                } else {
                    state.connections.unmarked.insert(*adapter);
                }
            }
        }
        ConnectionIntent::Connect(adapter) => {
            if adapter.is_an_agent() {
                begin(
                    state,
                    *adapter,
                    Work::Connecting {
                        arguments: Vec::new(),
                    },
                );
            }
        }
        ConnectionIntent::Disconnect(adapter) => disconnect(state, *adapter),
        ConnectionIntent::ListRepositories => {
            if !state.connections.is_working(IncludedAdapter::Actions) {
                state.connections.repositories = RepositoryListing::Reading;
            }
        }
        ConnectionIntent::Watch(chosen) => {
            let RepositoryListing::Listed(listed) = &state.connections.repositories else {
                return;
            };
            let arguments: Vec<String> = listed
                .iter()
                .filter(|repository| chosen.contains(repository))
                .cloned()
                .collect();
            if !arguments.is_empty() {
                state.connections.repositories = RepositoryListing::Closed;
                begin(
                    state,
                    IncludedAdapter::Actions,
                    Work::Connecting { arguments },
                );
            }
        }
    }
}

pub(crate) fn record(state: &mut NotchState, report: ConnectionReport) {
    let connections = &mut state.connections;
    match report {
        ConnectionReport::Inspected {
            adapter,
            installation,
            hooks,
        } => {
            if !connections.is_working(adapter) {
                connections.agents.insert(
                    adapter,
                    AgentConnection {
                        installation,
                        hooks,
                    },
                );
            }
        }
        ConnectionReport::Connected { adapter, hooks } => {
            if let Some(Work::Connecting { arguments }) = connections.working.get(&adapter).cloned()
            {
                connections.working.remove(&adapter);
                follow(connections, adapter, hooks);
                include(state, adapter, arguments);
                forget_the_changed_hooks(state, adapter);
            }
        }
        ConnectionReport::NotConnected { adapter, hooks } => {
            if matches!(
                connections.working.get(&adapter),
                Some(Work::Connecting { .. })
            ) {
                connections.working.remove(&adapter);
                follow(connections, adapter, hooks);
            }
        }
        ConnectionReport::Disconnected { adapter, hooks } => {
            if connections.working.get(&adapter) == Some(&Work::Disconnecting) {
                connections.working.remove(&adapter);
                follow(connections, adapter, hooks);
                forget_the_changed_hooks(state, adapter);
            }
        }
        ConnectionReport::Listed(outcome) => {
            if connections.repositories == RepositoryListing::Reading {
                connections.repositories = match outcome {
                    Ok(repositories) => RepositoryListing::Listed(
                        repositories
                            .into_iter()
                            .filter(|repository| is_a_repository(repository))
                            .take(MOST_REPOSITORIES)
                            .collect(),
                    ),
                    Err(fault) => RepositoryListing::Failed(fault),
                };
            }
        }
    }
}

pub(crate) fn connect_marked(state: &mut NotchState) {
    for adapter in state.connections.marked() {
        begin(
            state,
            adapter,
            Work::Connecting {
                arguments: Vec::new(),
            },
        );
    }
}

fn begin(state: &mut NotchState, adapter: IncludedAdapter, work: Work) {
    state.connections.working.entry(adapter).or_insert(work);
}

fn disconnect(state: &mut NotchState, adapter: IncludedAdapter) {
    if state.connections.is_working(adapter) {
        return;
    }
    exclude(state, adapter);
    if adapter == IncludedAdapter::Actions {
        state.connections.repositories = RepositoryListing::Closed;
    } else {
        begin(state, adapter, Work::Disconnecting);
    }
}

fn forget_the_changed_hooks(state: &mut NotchState, adapter: IncludedAdapter) {
    state
        .packages
        .changed_hooks
        .retain(|identifier| identifier.0 != adapter.name());
}

fn follow(connections: &mut ConnectionState, adapter: IncludedAdapter, hooks: Hooks) {
    let mut connection = connections.of(adapter);
    connection.hooks = hooks;
    connections.agents.insert(adapter, connection);
}

fn is_a_repository(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    let is_a_part = |part: &&str| {
        !part.is_empty()
            && part.len() <= 100
            && !matches!(*part, "." | "..")
            && !part.starts_with('-')
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    };
    parts.len() == 2 && parts.iter().all(is_a_part)
}
