use blossom_application::{mode, state};

use crate::adapter::Adapter;

#[derive(uniffi::Record)]
pub struct Introduction {
    pub step: IntroductionStep,
    pub position: u32,
    pub count: u32,
    pub adapters: Vec<Adapter>,
    pub opens_at_login: bool,
}

#[derive(uniffi::Enum)]
pub enum IntroductionStep {
    Welcome,
    Agents,
    Login,
}

impl From<mode::Introduction> for Introduction {
    fn from(introduction: mode::Introduction) -> Self {
        Self {
            step: match introduction.step {
                state::IntroductionStep::Welcome => IntroductionStep::Welcome,
                state::IntroductionStep::Agents => IntroductionStep::Agents,
                state::IntroductionStep::Login => IntroductionStep::Login,
            },
            position: u32::try_from(introduction.position).unwrap_or(u32::MAX),
            count: u32::try_from(introduction.count).unwrap_or(u32::MAX),
            adapters: introduction
                .adapters
                .into_iter()
                .map(Adapter::from)
                .collect(),
            opens_at_login: introduction.opens_at_login,
        }
    }
}
