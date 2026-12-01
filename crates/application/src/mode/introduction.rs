use crate::adapter::AdapterSummary;
use crate::state::{IntroductionStep, NotchState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Introduction {
    pub step: IntroductionStep,
    pub position: usize,
    pub count: usize,
    pub adapters: Vec<AdapterSummary>,
    pub opens_at_login: bool,
}

impl Introduction {
    pub fn project(state: &NotchState) -> Option<Self> {
        let step = state.introduction.filter(|_| !state.is_concealed())?;

        Some(Self {
            step,
            position: step.position(),
            count: IntroductionStep::ALL.len(),
            adapters: AdapterSummary::all(state),
            opens_at_login: state.preferences.opens_at_login,
        })
    }
}
