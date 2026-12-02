use blossom_domain::agent::AgentIdentity;
use blossom_domain::priority::Priority;
use blossom_domain::session::Session;

use super::CommandResult;
use crate::command::Command;
use crate::mode::ProjectSummary;

pub struct Candidate {
    pub words: String,
    pub result: CommandResult,
}

impl Candidate {
    pub fn of_blossom(words: &str, command: Command, count: Option<usize>, is_on: bool) -> Self {
        Self {
            words: words.to_owned(),
            result: CommandResult {
                count,
                is_on,
                ..plain(command)
            },
        }
    }

    pub fn of_plugin(words: String, command: Command, title: Option<String>) -> Self {
        Self {
            words,
            result: CommandResult {
                title,
                ..plain(command)
            },
        }
    }

    pub fn of_request(agent: AgentIdentity, description: String, command: Command) -> Self {
        Self {
            words: format!("{} {description}", agent.display_name),
            result: CommandResult {
                agent: Some(agent),
                title: Some(description),
                ..plain(command)
            },
        }
    }

    pub fn of_session(
        agent: &AgentIdentity,
        session: &Session,
        priority: Priority,
        is_in_project: bool,
    ) -> Self {
        let name = session.name();
        Self {
            words: format!(
                "{} {}",
                agent.display_name,
                name.as_deref().unwrap_or_default()
            ),
            result: CommandResult {
                agent: Some(agent.clone()),
                title: if is_in_project {
                    session.current_title().cloned()
                } else {
                    name
                },
                branch: session.branch.clone(),
                is_in_project,
                priority: Some(priority),
                ..plain(Command::OpenSession(session.identifier.clone()))
            },
        }
    }

    pub fn of_project(agent: &AgentIdentity, summary: ProjectSummary) -> Self {
        let project = summary.project.clone();
        Self {
            words: format!("{} {}", agent.display_name, project.name),
            result: CommandResult {
                agent: Some(agent.clone()),
                title: Some(project.name.clone()),
                project: Some(summary),
                ..plain(Command::ToggleProject(project))
            },
        }
    }

    pub fn answers(&self, query: &[String]) -> bool {
        let words = self.words.to_lowercase();
        query.iter().all(|word| words.contains(word.as_str()))
    }
}

fn plain(command: Command) -> CommandResult {
    CommandResult {
        command,
        agent: None,
        title: None,
        branch: None,
        project: None,
        is_in_project: false,
        priority: None,
        count: None,
        is_on: false,
        is_selected: false,
    }
}
