use super::UpdateRefusal;

pub const UPDATE_KEY_MARKER: &str = "the-public-key-of-the-maintainer-goes-here";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateConditions {
    pub is_release_build: bool,
    pub public_key: String,
    pub is_translocated: bool,
    pub is_on_read_only_volume: bool,
    pub can_write_the_folder: bool,
}

impl UpdateConditions {
    pub fn refusal(&self) -> Option<UpdateRefusal> {
        if !self.is_release_build {
            Some(UpdateRefusal::DevelopmentBuild)
        } else if self.public_key == UPDATE_KEY_MARKER {
            Some(UpdateRefusal::NoKey)
        } else if self.is_translocated {
            Some(UpdateRefusal::Translocated)
        } else if self.is_on_read_only_volume {
            Some(UpdateRefusal::ReadOnlyVolume)
        } else if !self.can_write_the_folder {
            Some(UpdateRefusal::UnwritableFolder)
        } else {
            None
        }
    }
}
