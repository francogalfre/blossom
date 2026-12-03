use blossom_domain::priority::Priority;
use blossom_domain::session::Session;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityLine {
    Known(String),
    Unknown,
}

impl ActivityLine {
    pub fn of(session: &Session, priority: Priority) -> Option<Self> {
        if priority != Priority::Routine || !session.stages.is_empty() {
            return None;
        }
        Some(session.activity.as_ref().map_or(Self::Unknown, |activity| {
            Self::Known(activity.description.clone())
        }))
    }
}
