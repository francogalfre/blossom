use blossom_domain::priority::Priority;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Attention {
    NeedsYou,
    Working,
    Failed,
    Done,
}

impl From<Priority> for Attention {
    fn from(priority: Priority) -> Self {
        match priority {
            Priority::NeedsYou => Self::NeedsYou,
            Priority::Routine => Self::Working,
            Priority::Failed => Self::Failed,
            Priority::Done => Self::Done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_needs_you_comes_first_then_what_works_then_what_finished() {
        let mut priorities = [
            Priority::Done,
            Priority::Failed,
            Priority::Routine,
            Priority::NeedsYou,
        ];
        priorities.sort_by_key(|priority| Attention::from(*priority));

        assert_eq!(
            priorities,
            [
                Priority::NeedsYou,
                Priority::Routine,
                Priority::Failed,
                Priority::Done,
            ]
        );
    }
}
