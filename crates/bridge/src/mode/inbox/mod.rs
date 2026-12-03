mod matter;
mod row;
mod subject;

use blossom_application::mode;
use matter::InboxMatter;
use row::InboxRow;
pub use subject::InboxSubject;

#[derive(uniffi::Record)]
pub struct Inbox {
    pub rows: Vec<InboxRow>,
    pub working_count: u32,
    pub has_opened_by_itself: bool,
}

impl From<mode::Inbox> for Inbox {
    fn from(inbox: mode::Inbox) -> Self {
        Self {
            rows: inbox.rows.into_iter().map(InboxRow::from).collect(),
            working_count: u32::try_from(inbox.working_count).unwrap_or(u32::MAX),
            has_opened_by_itself: inbox.has_opened_by_itself,
        }
    }
}
