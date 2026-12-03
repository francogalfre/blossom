mod activity;
mod changes;
mod identifier;
mod output;
mod plan;
mod progress;
mod stage;
mod status;
mod step;
mod terminal;

pub use activity::Activity;
pub use changes::{ChangeKind, ChangedFile, Changes};
pub use identifier::SessionIdentifier;
pub use output::Output;
pub use plan::PlanEntry;
pub use progress::Progress;
pub use stage::{Stage, StageStatus};
pub use status::SessionStatus;
pub use step::{Step, StepStatus};
pub use terminal::Terminal;

use crate::address::WebAddress;
use crate::agent::AgentIdentifier;
use crate::time::EpochMilliseconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub identifier: SessionIdentifier,
    pub agent_identifier: AgentIdentifier,
    pub status: SessionStatus,
    pub title: Option<String>,
    pub given_title: Option<String>,
    pub branch: Option<String>,
    pub project: Option<String>,
    pub reason: Option<String>,
    pub since: EpochMilliseconds,
    pub turn_began: EpochMilliseconds,
    pub activity: Option<Activity>,
    pub stages: Vec<Stage>,
    pub web_address: Option<WebAddress>,
    pub terminal: Option<Box<Terminal>>,
    pub context: Vec<String>,
    pub running_subagents: u32,
    pub steps: Vec<Step>,
    pub output: Output,
    pub changes: Option<Changes>,
}

impl Session {
    pub fn name(&self) -> Option<String> {
        match (&self.project, self.current_title()) {
            (Some(project), Some(title)) => Some(format!("{project} · {title}")),
            (project, title) => title.cloned().or_else(|| project.clone()),
        }
    }

    pub fn current_title(&self) -> Option<&String> {
        self.given_title.as_ref().or(self.title.as_ref())
    }

    pub fn current_stage(&self) -> Option<(usize, &Stage)> {
        self.first_stage(StageStatus::Working)
            .or_else(|| self.first_stage(StageStatus::Pending))
    }

    pub fn failed_stage(&self) -> Option<(usize, &Stage)> {
        self.first_stage(StageStatus::Failed)
    }

    fn first_stage(&self, status: StageStatus) -> Option<(usize, &Stage)> {
        self.stages
            .iter()
            .enumerate()
            .find(|(_, stage)| stage.status == status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_is_named_after_its_project_and_its_title() {
        let mut session = run(&[]);
        assert_eq!(session.name(), None);

        session.project = Some("blossom".to_owned());
        assert_eq!(session.name().as_deref(), Some("blossom"));

        session.title = Some("ci".to_owned());
        assert_eq!(session.name().as_deref(), Some("blossom · ci"));

        session.project = None;
        assert_eq!(session.name().as_deref(), Some("ci"));
    }

    #[test]
    fn a_given_title_takes_the_place_of_the_title_of_the_adapter() {
        let mut session = run(&[]);
        session.project = Some("blossom".to_owned());
        session.title = Some("ci".to_owned());
        session.given_title = Some("release checks".to_owned());

        assert_eq!(
            session.current_title().map(String::as_str),
            Some("release checks")
        );
        assert_eq!(session.name().as_deref(), Some("blossom · release checks"));

        session.given_title = None;
        assert_eq!(session.name().as_deref(), Some("blossom · ci"));
    }

    #[test]
    fn the_current_stage_is_the_first_that_works() {
        let session = run(&[
            StageStatus::Completed,
            StageStatus::Pending,
            StageStatus::Working,
            StageStatus::Working,
        ]);

        assert_eq!(session.current_stage(), Some((2, &session.stages[2])));
    }

    #[test]
    fn between_two_stages_the_current_one_is_the_next_to_start() {
        let session = run(&[
            StageStatus::Completed,
            StageStatus::Skipped,
            StageStatus::Pending,
            StageStatus::Pending,
        ]);

        assert_eq!(session.current_stage(), Some((2, &session.stages[2])));
    }

    #[test]
    fn a_run_whose_stages_all_ended_has_no_current_stage() {
        let session = run(&[StageStatus::Completed, StageStatus::Failed]);

        assert_eq!(session.current_stage(), None);
        assert_eq!(run(&[]).current_stage(), None);
    }

    #[test]
    fn the_failed_stage_is_the_first_that_failed() {
        let session = run(&[
            StageStatus::Completed,
            StageStatus::Failed,
            StageStatus::Failed,
            StageStatus::Skipped,
        ]);

        assert_eq!(session.failed_stage(), Some((1, &session.stages[1])));
        assert_eq!(run(&[StageStatus::Completed]).failed_stage(), None);
    }

    fn run(statuses: &[StageStatus]) -> Session {
        Session {
            identifier: SessionIdentifier("run".to_owned()),
            agent_identifier: AgentIdentifier("service".to_owned()),
            status: SessionStatus::Working,
            title: None,
            branch: None,
            project: None,
            reason: None,
            since: EpochMilliseconds(0),
            turn_began: EpochMilliseconds(0),
            activity: None,
            stages: statuses
                .iter()
                .enumerate()
                .map(|(index, &status)| Stage {
                    name: format!("stage {index}"),
                    status,
                })
                .collect(),
            web_address: None,
            terminal: None,
            context: Vec::new(),
            given_title: None,
            running_subagents: 0,
            changes: None,
            steps: Vec::new(),
            output: Output::default(),
        }
    }
}
