use blossom_application::mode;

#[derive(uniffi::Record)]
pub struct CurrentStage {
    pub name: String,
    pub position: u32,
    pub count: u32,
}

impl From<mode::CurrentStage> for CurrentStage {
    fn from(stage: mode::CurrentStage) -> Self {
        Self {
            name: stage.name,
            position: u32::try_from(stage.position).unwrap_or(u32::MAX),
            count: u32::try_from(stage.count).unwrap_or(u32::MAX),
        }
    }
}
