use blossom_application::mode;

#[derive(uniffi::Record)]
pub struct OfferedFolder {
    pub path: String,
    pub name: String,
    pub session_count: u32,
    pub is_chosen: bool,
    pub is_remembered: bool,
}

impl From<mode::OfferedFolder> for OfferedFolder {
    fn from(offered: mode::OfferedFolder) -> Self {
        Self {
            path: offered.path,
            name: offered.name,
            session_count: u32::try_from(offered.session_count).unwrap_or(u32::MAX),
            is_chosen: offered.is_chosen,
            is_remembered: offered.is_remembered,
        }
    }
}
