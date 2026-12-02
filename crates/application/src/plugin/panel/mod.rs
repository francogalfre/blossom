mod block;
mod button;
mod content;
mod link;
mod meter;
mod open;
mod row;
mod timed;

pub use block::Block;
pub use button::Button;
pub use content::PanelContent;
pub use link::Link;
pub use meter::Meter;
pub use open::OpenPanel;
pub use row::Row;
pub use timed::TimedRow;

use super::CommandIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub title: String,
    pub subtitle: Option<String>,
    pub blocks: Vec<Block>,
}

impl Panel {
    pub fn commands(&self) -> impl Iterator<Item = &CommandIdentifier> {
        self.blocks
            .iter()
            .flat_map(|block| match block {
                Block::Buttons(buttons) => buttons.as_slice(),
                Block::Rows(_)
                | Block::Chips(_)
                | Block::Code(_)
                | Block::Meters(_)
                | Block::Links(_)
                | Block::Timers(_) => &[],
            })
            .map(|button| &button.command)
    }
}
