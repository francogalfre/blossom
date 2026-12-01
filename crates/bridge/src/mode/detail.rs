use blossom_application::mode;

use super::peek::SessionRow;
use crate::stage::Stage;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct SessionDetail {
    pub agent: Tile,
    pub row: SessionRow,
    pub can_be_dismissed: bool,
    pub stages: Vec<Stage>,
    pub web_address: Option<String>,
}

impl From<mode::SessionDetail> for SessionDetail {
    fn from(detail: mode::SessionDetail) -> Self {
        Self {
            agent: detail.agent.into(),
            row: detail.row.into(),
            can_be_dismissed: detail.can_be_dismissed,
            stages: detail.stages.into_iter().map(Stage::from).collect(),
            web_address: detail
                .web_address
                .map(|web_address| web_address.text().to_owned()),
        }
    }
}
