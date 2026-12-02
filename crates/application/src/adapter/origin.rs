use crate::configuration::AdapterSource;
use crate::connection::IncludedAdapter;
use crate::package::PackageIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterOrigin {
    Own,
    Included(IncludedAdapter),
    Package(PackageIdentifier),
}

impl AdapterOrigin {
    pub fn of(source: &AdapterSource) -> Self {
        match source {
            AdapterSource::Command(_) => Self::Own,
            AdapterSource::Package { identifier, .. } => IncludedAdapter::named(&identifier.0)
                .map_or_else(|| Self::Package(identifier.clone()), Self::Included),
        }
    }

    pub fn included(&self) -> Option<IncludedAdapter> {
        match self {
            Self::Included(included) => Some(*included),
            Self::Own | Self::Package(_) => None,
        }
    }
}
