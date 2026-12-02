use blossom_application::state::IntroductionStep;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum IntroductionDocument {
    Welcome,
    Agents,
    Keyboard,
}

impl From<IntroductionStep> for IntroductionDocument {
    fn from(step: IntroductionStep) -> Self {
        match step {
            IntroductionStep::Welcome => Self::Welcome,
            IntroductionStep::Agents => Self::Agents,
            IntroductionStep::Keyboard => Self::Keyboard,
        }
    }
}

impl From<IntroductionDocument> for IntroductionStep {
    fn from(document: IntroductionDocument) -> Self {
        match document {
            IntroductionDocument::Welcome => Self::Welcome,
            IntroductionDocument::Agents => Self::Agents,
            IntroductionDocument::Keyboard => Self::Keyboard,
        }
    }
}
