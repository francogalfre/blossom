use blossom_application::adapter;
use blossom_application::package::PackageVersion;

use crate::connection::IncludedAdapter;

#[derive(uniffi::Enum)]
pub enum AdapterOrigin {
    Own,
    Included {
        adapter: IncludedAdapter,
    },
    Package {
        identifier: String,
        version: Option<String>,
    },
}

impl AdapterOrigin {
    pub(super) fn of(origin: adapter::AdapterOrigin, version: Option<PackageVersion>) -> Self {
        match origin {
            adapter::AdapterOrigin::Own => Self::Own,
            adapter::AdapterOrigin::Included(adapter) => Self::Included {
                adapter: adapter.into(),
            },
            adapter::AdapterOrigin::Package(identifier) => Self::Package {
                identifier: identifier.0,
                version: version.map(|version| version.to_string()),
            },
        }
    }
}
