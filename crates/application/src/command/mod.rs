mod search;

pub use search::CommandSearch;

use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    ShowRequest(RequestIdentifier),
    OpenSession(SessionIdentifier),
    DismissFinishedSessions,
    OpenSettings,
    HideUntilNeeded,
    Quit,
}
