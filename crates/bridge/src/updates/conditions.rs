use blossom_application::updates;

#[derive(uniffi::Record)]
pub struct UpdateConditions {
    pub is_release_build: bool,
    pub public_key: String,
    pub is_translocated: bool,
    pub is_on_read_only_volume: bool,
    pub can_write_the_folder: bool,
}

impl From<UpdateConditions> for updates::UpdateConditions {
    fn from(conditions: UpdateConditions) -> Self {
        Self {
            is_release_build: conditions.is_release_build,
            public_key: conditions.public_key,
            is_translocated: conditions.is_translocated,
            is_on_read_only_volume: conditions.is_on_read_only_volume,
            can_write_the_folder: conditions.can_write_the_folder,
        }
    }
}
