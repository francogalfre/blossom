mod group;
mod kind;
mod result;
#[cfg(test)]
mod tests;

pub use group::CommandGroup;
pub use kind::CommandGroupKind;
pub use result::CommandResult;

use super::Menu;
use crate::command::{Command, CommandSearch};
use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandBar {
    pub query: String,
    pub groups: Vec<CommandGroup>,
}

struct Candidate {
    words: String,
    result: CommandResult,
}

impl CommandBar {
    pub fn project(state: &NotchState, search: &CommandSearch) -> Self {
        let query: Vec<String> = search
            .query
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        let groups = [
            (CommandGroupKind::WaitingForYou, Self::requests(state)),
            (CommandGroupKind::Sessions, Self::sessions(state)),
            (CommandGroupKind::Blossom, Self::blossom(state)),
        ]
        .into_iter()
        .map(|(kind, candidates)| CommandGroup {
            kind,
            results: candidates
                .into_iter()
                .filter(|candidate| candidate.answers(&query))
                .map(|candidate| CommandResult {
                    is_selected: search.selected.as_ref() == Some(&candidate.result.command),
                    ..candidate.result
                })
                .collect(),
        })
        .filter(|group| !group.results.is_empty())
        .collect();

        Self {
            query: search.query.clone(),
            groups,
        }
    }

    pub fn commands(&self) -> impl Iterator<Item = &Command> {
        self.groups
            .iter()
            .flat_map(|group| &group.results)
            .map(|result| &result.command)
    }

    fn requests(state: &NotchState) -> Vec<Candidate> {
        PendingRequest::all(state)
            .into_iter()
            .map(|request| Candidate {
                words: format!("{} {}", request.agent.display_name, request.description),
                result: CommandResult {
                    command: Command::ShowRequest(request.identifier),
                    agent: Some(request.agent),
                    title: Some(request.description),
                    count: None,
                    is_on: false,
                    is_selected: false,
                },
            })
            .collect()
    }

    fn sessions(state: &NotchState) -> Vec<Candidate> {
        state
            .agents
            .iter()
            .flat_map(|agent| {
                state
                    .sessions
                    .iter()
                    .filter(|session| session.agent_identifier == agent.identifier)
                    .map(|session| Candidate {
                        words: format!(
                            "{} {}",
                            agent.display_name,
                            session.title.as_deref().unwrap_or_default()
                        ),
                        result: CommandResult {
                            command: Command::OpenSession(session.identifier.clone()),
                            agent: Some(agent.clone()),
                            title: session.title.clone(),
                            count: None,
                            is_on: false,
                            is_selected: false,
                        },
                    })
            })
            .collect()
    }

    fn blossom(state: &NotchState) -> Vec<Candidate> {
        let menu = Menu::project(state);
        let finished_count = Some(menu.finished_count).filter(|count| *count > 0);
        let dismissal = finished_count.map(|count| {
            Candidate::of_blossom(
                "dismiss finished sessions",
                Command::DismissFinishedSessions,
                Some(count),
                false,
            )
        });

        dismissal
            .into_iter()
            .chain([
                Candidate::of_blossom("settings preferences", Command::OpenSettings, None, false),
                Candidate::of_blossom(
                    "hide until something needs you",
                    Command::HideUntilNeeded,
                    None,
                    menu.hides_until_needed,
                ),
                Candidate::of_blossom("quit blossom", Command::Quit, None, false),
            ])
            .collect()
    }
}

impl Candidate {
    fn of_blossom(words: &str, command: Command, count: Option<usize>, is_on: bool) -> Self {
        Self {
            words: words.to_owned(),
            result: CommandResult {
                command,
                agent: None,
                title: None,
                count,
                is_on,
                is_selected: false,
            },
        }
    }

    fn answers(&self, query: &[String]) -> bool {
        let words = self.words.to_lowercase();
        query.iter().all(|word| words.contains(word.as_str()))
    }
}
