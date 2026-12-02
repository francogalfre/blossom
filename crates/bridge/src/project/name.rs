use blossom_application::project;

#[derive(uniffi::Enum)]
pub enum ProjectName {
    Known { name: String },
    Unknown,
}

impl From<project::ProjectName> for ProjectName {
    fn from(name: project::ProjectName) -> Self {
        match name {
            project::ProjectName::Known(name) => Self::Known { name },
            project::ProjectName::Unknown => Self::Unknown,
        }
    }
}

impl From<ProjectName> for project::ProjectName {
    fn from(name: ProjectName) -> Self {
        match name {
            ProjectName::Known { name } => Self::Known(name),
            ProjectName::Unknown => Self::Unknown,
        }
    }
}
