use blossom_domain::priority::Priority;

#[derive(uniffi::Enum)]
pub enum Badge {
    NeedsYou,
    Failed,
    Done,
}

impl Badge {
    pub fn for_priority(priority: Priority) -> Option<Self> {
        match priority {
            Priority::Routine => None,
            Priority::Done => Some(Self::Done),
            Priority::Failed => Some(Self::Failed),
            Priority::NeedsYou => Some(Self::NeedsYou),
        }
    }
}
