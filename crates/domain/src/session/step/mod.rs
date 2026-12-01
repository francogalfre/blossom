mod status;

pub use status::StepStatus;

use super::PlanEntry;
use crate::time::EpochMilliseconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub content: String,
    pub status: StepStatus,
    pub began_at: Option<EpochMilliseconds>,
    pub ended_at: Option<EpochMilliseconds>,
}

impl Step {
    pub fn planned(previous: &[Step], entries: Vec<PlanEntry>, at: EpochMilliseconds) -> Vec<Step> {
        let mut is_paired = vec![false; previous.len()];
        entries
            .into_iter()
            .map(|entry| {
                let pair = previous
                    .iter()
                    .enumerate()
                    .find(|(index, step)| !is_paired[*index] && step.content == entry.content);
                let (began_at, ended_at) = match pair {
                    Some((index, step)) => {
                        is_paired[index] = true;
                        (step.began_at, step.ended_at)
                    }
                    None => (None, None),
                };
                Self::moved(entry, began_at, ended_at, at)
            })
            .collect()
    }

    fn moved(
        entry: PlanEntry,
        began_at: Option<EpochMilliseconds>,
        ended_at: Option<EpochMilliseconds>,
        at: EpochMilliseconds,
    ) -> Self {
        let (began_at, ended_at) = match entry.status {
            StepStatus::Pending => (None, None),
            StepStatus::Working => (began_at.or(Some(at)), None),
            StepStatus::Completed | StepStatus::Failed => (began_at, ended_at.or(Some(at))),
        };
        Self {
            content: entry.content,
            status: entry.status,
            began_at,
            ended_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_begins_when_it_first_works_and_ends_when_it_first_finishes() {
        let pending = Step::planned(&[], vec![entry("Build", StepStatus::Pending)], moment(1));
        let working = Step::planned(
            &pending,
            vec![entry("Build", StepStatus::Working)],
            moment(2),
        );
        let still = Step::planned(
            &working,
            vec![entry("Build", StepStatus::Working)],
            moment(3),
        );
        let done = Step::planned(
            &still,
            vec![entry("Build", StepStatus::Completed)],
            moment(4),
        );
        let failed = Step::planned(&done, vec![entry("Build", StepStatus::Failed)], moment(5));

        assert_eq!(moments(&pending), [(None, None)]);
        assert_eq!(moments(&working), [(Some(moment(2)), None)]);
        assert_eq!(moments(&still), [(Some(moment(2)), None)]);
        assert_eq!(moments(&done), [(Some(moment(2)), Some(moment(4)))]);
        assert_eq!(moments(&failed), [(Some(moment(2)), Some(moment(4)))]);
    }

    #[test]
    fn a_step_that_arrives_finished_has_no_beginning() {
        let done = Step::planned(&[], vec![entry("Read", StepStatus::Completed)], moment(9));

        assert_eq!(moments(&done), [(None, Some(moment(9)))]);
    }

    #[test]
    fn an_entry_inserted_in_the_middle_changes_no_other_time() {
        let before = Step::planned(
            &[],
            vec![
                entry("Read", StepStatus::Working),
                entry("Test", StepStatus::Pending),
            ],
            moment(1),
        );
        let read_done = Step::planned(
            &before,
            vec![
                entry("Read", StepStatus::Completed),
                entry("Test", StepStatus::Working),
            ],
            moment(2),
        );
        let inserted = Step::planned(
            &read_done,
            vec![
                entry("Read", StepStatus::Completed),
                entry("Write", StepStatus::Pending),
                entry("Test", StepStatus::Working),
            ],
            moment(3),
        );

        assert_eq!(
            moments(&inserted),
            [
                (Some(moment(1)), Some(moment(2))),
                (None, None),
                (Some(moment(2)), None),
            ]
        );
    }

    #[test]
    fn entries_with_the_same_content_are_paired_in_order() {
        let before = Step::planned(
            &[],
            vec![
                entry("Run", StepStatus::Completed),
                entry("Run", StepStatus::Working),
            ],
            moment(1),
        );
        let after = Step::planned(
            &before,
            vec![
                entry("Run", StepStatus::Completed),
                entry("Run", StepStatus::Completed),
            ],
            moment(2),
        );

        assert_eq!(
            moments(&after),
            [(None, Some(moment(1))), (Some(moment(1)), Some(moment(2)))]
        );
    }

    #[test]
    fn a_step_that_goes_back_loses_its_moments_as_far_as_it_went() {
        let done = Step::planned(
            &[],
            vec![
                entry("Lint", StepStatus::Working),
                entry("Test", StepStatus::Working),
            ],
            moment(1),
        );
        let done = Step::planned(
            &done,
            vec![
                entry("Lint", StepStatus::Completed),
                entry("Test", StepStatus::Failed),
            ],
            moment(2),
        );
        let back = Step::planned(
            &done,
            vec![
                entry("Lint", StepStatus::Pending),
                entry("Test", StepStatus::Working),
            ],
            moment(3),
        );

        assert_eq!(moments(&back), [(None, None), (Some(moment(1)), None)]);
    }

    fn entry(content: &str, status: StepStatus) -> PlanEntry {
        PlanEntry {
            content: content.to_owned(),
            status,
        }
    }

    fn moment(milliseconds: u64) -> EpochMilliseconds {
        EpochMilliseconds(milliseconds)
    }

    fn moments(steps: &[Step]) -> Vec<(Option<EpochMilliseconds>, Option<EpochMilliseconds>)> {
        steps
            .iter()
            .map(|step| (step.began_at, step.ended_at))
            .collect()
    }
}
