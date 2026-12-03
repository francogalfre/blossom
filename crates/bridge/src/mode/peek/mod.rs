mod activity;
mod entry;
mod group;
mod limits;
mod listing;
mod member;
mod project;
mod renaming;
mod row;
mod shared;

use blossom_application::mode;
use listing::PeekListing;
use renaming::ShownRenaming;
pub use row::SessionRow;

#[derive(uniffi::Record)]
pub struct Peek {
    pub listing: PeekListing,
    pub session_count: u32,
    pub renaming: Option<ShownRenaming>,
    pub has_opened_by_itself: bool,
    #[uniffi(default = false)]
    pub offers_a_new_session: bool,
}

impl From<mode::Peek> for Peek {
    fn from(peek: mode::Peek) -> Self {
        Self {
            listing: peek.listing.into(),
            session_count: u32::try_from(peek.session_count).unwrap_or(u32::MAX),
            renaming: peek.renaming.map(ShownRenaming::from),
            has_opened_by_itself: peek.has_opened_by_itself,
            offers_a_new_session: peek.offers_a_new_session,
        }
    }
}
