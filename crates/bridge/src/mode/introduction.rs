use blossom_application::{mode, state};

use crate::connection::{IncludedAdapter, Installation};
use crate::preferences::Shortcut;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Introduction {
    pub step: IntroductionStep,
    pub position: u32,
    pub count: u32,
    pub agents: Vec<IntroducedAgent>,
    pub chosen: Vec<Tile>,
    pub shortcut: Shortcut,
}

#[derive(uniffi::Record)]
pub struct IntroducedAgent {
    pub adapter: IncludedAdapter,
    pub tile: Tile,
    pub installation: Installation,
    pub is_marked: bool,
}

#[derive(uniffi::Enum)]
pub enum IntroductionStep {
    Welcome,
    Agents,
    Keyboard,
}

impl From<mode::Introduction> for Introduction {
    fn from(introduction: mode::Introduction) -> Self {
        Self {
            step: match introduction.step {
                state::IntroductionStep::Welcome => IntroductionStep::Welcome,
                state::IntroductionStep::Agents => IntroductionStep::Agents,
                state::IntroductionStep::Keyboard => IntroductionStep::Keyboard,
            },
            position: u32::try_from(introduction.position).unwrap_or(u32::MAX),
            count: u32::try_from(introduction.count).unwrap_or(u32::MAX),
            agents: introduction
                .agents
                .into_iter()
                .map(|agent| IntroducedAgent {
                    adapter: agent.adapter.into(),
                    tile: agent.identity.into(),
                    installation: agent.installation.into(),
                    is_marked: agent.is_marked,
                })
                .collect(),
            chosen: introduction.chosen.into_iter().map(Tile::from).collect(),
            shortcut: introduction.shortcut.into(),
        }
    }
}
