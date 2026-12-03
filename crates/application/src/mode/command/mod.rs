mod candidate;
mod group;
mod kind;
mod result;
#[cfg(test)]
mod tests;

pub use group::CommandGroup;
pub use kind::CommandGroupKind;
pub use result::CommandResult;

use super::{Menu, ProjectSummary};
use crate::command::{Command, CommandSearch};
use crate::fresh::changes::is_offered;
use crate::inbox;
use crate::project::Listing;
use crate::state::{NotchState, PanelForm, PendingRequest};
use candidate::Candidate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandBar {
    pub query: String,
    pub groups: Vec<CommandGroup>,
}

impl CommandBar {
    pub fn project(state: &NotchState, search: &CommandSearch) -> Self {
        let query: Vec<String> = search
            .query
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        let groups = [(CommandGroupKind::WaitingForYou, Self::requests(state))]
            .into_iter()
            .chain(Self::plugins(state))
            .chain([
                (
                    CommandGroupKind::Sessions,
                    Self::sessions(state, search, query.is_empty()),
                ),
                (CommandGroupKind::Blossom, Self::blossom(state)),
            ])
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

    pub fn offers(state: &NotchState, command: &Command) -> bool {
        let Some(PanelForm::Command(search)) = &state.panel else {
            return false;
        };
        Self::project(state, search)
            .commands()
            .any(|offered| offered == command)
    }

    pub fn commands(&self) -> impl Iterator<Item = &Command> {
        self.groups
            .iter()
            .flat_map(|group| &group.results)
            .map(|result| &result.command)
    }

    fn requests(state: &NotchState) -> Vec<Candidate> {
        let inbox = inbox::holds_several(state).then(|| {
            Candidate::of_blossom(
                "what needs you list",
                Command::OpenInbox,
                Some(inbox::items(state).len()),
                false,
            )
        });
        let requests = PendingRequest::all(state).into_iter().map(|request| {
            let description = request.description();
            Candidate::of_request(
                request.agent,
                description,
                Command::ShowRequest(request.identifier),
            )
        });
        inbox.into_iter().chain(requests).collect()
    }

    fn plugins(state: &NotchState) -> Vec<(CommandGroupKind, Vec<Candidate>)> {
        state
            .plugins
            .installed
            .iter()
            .filter(|plugin| state.plugins.is_enabled(&plugin.identifier))
            .filter_map(|plugin| {
                let description = state.plugins.description(&plugin.identifier)?;
                let name = &description.display_name;
                let commands = description.contributions.commands.iter().map(|command| {
                    Candidate::of_plugin(
                        format!("{name} {}", command.title),
                        Command::AskPlugin {
                            plugin: plugin.identifier.clone(),
                            command: command.identifier.clone(),
                        },
                        Some(command.title.clone()),
                    )
                });
                let panel = description.contributions.has_panel.then(|| {
                    Candidate::of_plugin(
                        format!("{name} open its panel"),
                        Command::OpenPluginPanel(plugin.identifier.clone()),
                        None,
                    )
                });
                let candidates: Vec<Candidate> = commands.chain(panel).collect();
                Some((
                    CommandGroupKind::Plugin(Box::new(description.clone())),
                    candidates,
                ))
            })
            .collect()
    }

    fn sessions(state: &NotchState, search: &CommandSearch, is_grouped: bool) -> Vec<Candidate> {
        state
            .agents
            .iter()
            .flat_map(|agent| {
                let sessions = state
                    .sessions
                    .iter()
                    .filter(|session| session.agent_identifier == agent.identifier)
                    .map(AsRef::as_ref);
                let listings = if is_grouped {
                    Listing::of(sessions)
                } else {
                    sessions.map(Listing::Alone).collect()
                };
                listings.into_iter().flat_map(|listing| match listing {
                    Listing::Alone(session) => vec![Candidate::of_session(
                        agent,
                        session,
                        state.priority_of(session),
                        false,
                    )],
                    Listing::Grouped(project, grouped) => {
                        let is_open = search.open_projects.contains(&project);
                        let summary = ProjectSummary::project(state, project, &grouped, is_open);
                        let rows = grouped.iter().filter(|_| is_open).map(|session| {
                            Candidate::of_session(agent, session, state.priority_of(session), true)
                        });
                        [Candidate::of_project(agent, summary)]
                            .into_iter()
                            .chain(rows)
                            .collect()
                    }
                })
            })
            .collect()
    }

    fn blossom(state: &NotchState) -> Vec<Candidate> {
        let menu = Menu::project(state);
        let dismissible_count = Some(menu.dismissible_count).filter(|count| *count > 0);
        let dismissal = dismissible_count.map(|count| {
            Candidate::of_blossom(
                "dismiss finished sessions",
                Command::DismissFinishedSessions,
                Some(count),
                false,
            )
        });

        let new_session = is_offered(state)
            .then(|| Candidate::of_blossom("new session start", Command::NewSession, None, false));

        new_session
            .into_iter()
            .chain(dismissal)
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
