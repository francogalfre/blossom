use blossom_application::mode;

use super::group::PeekGroup;
use super::limits::PeekLimits;
use super::shared::PeekProject;

#[derive(uniffi::Enum)]
pub enum PeekListing {
    Agents {
        groups: Vec<PeekGroup>,
    },
    Projects {
        projects: Vec<PeekProject>,
        limits: Vec<PeekLimits>,
    },
}

impl From<mode::PeekListing> for PeekListing {
    fn from(listing: mode::PeekListing) -> Self {
        match listing {
            mode::PeekListing::Agents(groups) => Self::Agents {
                groups: groups.into_iter().map(PeekGroup::from).collect(),
            },
            mode::PeekListing::Projects { projects, limits } => Self::Projects {
                projects: projects.into_iter().map(PeekProject::from).collect(),
                limits: limits.into_iter().map(PeekLimits::from).collect(),
            },
        }
    }
}
