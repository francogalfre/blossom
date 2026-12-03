use blossom_application::jump;

#[derive(uniffi::Enum)]
pub enum AgentApplication {
    T3Code,
    Orca,
}

impl From<jump::AgentApplication> for AgentApplication {
    fn from(application: jump::AgentApplication) -> Self {
        match application {
            jump::AgentApplication::T3Code => Self::T3Code,
            jump::AgentApplication::Orca => Self::Orca,
        }
    }
}
