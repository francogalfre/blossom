use blossom_application::state;

#[derive(uniffi::Record)]
pub struct RequestSource {
    pub adapter_name: Option<String>,
    pub position: Option<u32>,
    pub is_lookalike: bool,
}

impl From<state::RequestSource> for RequestSource {
    fn from(source: state::RequestSource) -> Self {
        Self {
            adapter_name: source.adapter_name,
            position: source
                .position
                .map(|position| u32::try_from(position).unwrap_or(u32::MAX)),
            is_lookalike: source.is_lookalike,
        }
    }
}
