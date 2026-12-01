mod group;
mod row;

use blossom_application::mode;
use group::PeekGroup;
pub use row::SessionRow;

#[derive(uniffi::Record)]
pub struct Peek {
    pub groups: Vec<PeekGroup>,
}

impl From<mode::Peek> for Peek {
    fn from(peek: mode::Peek) -> Self {
        Self {
            groups: peek.groups.into_iter().map(PeekGroup::from).collect(),
        }
    }
}
