use blossom_application::acting;

#[derive(uniffi::Record)]
pub struct ActingAgent {
    pub identifier: String,
    pub display_name: String,
    pub is_allowed: bool,
}

impl From<acting::ActingAgent> for ActingAgent {
    fn from(acting: acting::ActingAgent) -> Self {
        Self {
            identifier: acting.agent.identifier.0,
            display_name: acting.agent.display_name,
            is_allowed: acting.is_allowed,
        }
    }
}
