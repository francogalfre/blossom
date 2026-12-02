use blossom_application::adapter;

use crate::connection::IncludedAdapter;

#[derive(uniffi::Enum)]
pub enum AdapterOrigin {
    Own,
    Included { adapter: IncludedAdapter },
    Package { identifier: String },
}

impl From<adapter::AdapterOrigin> for AdapterOrigin {
    fn from(origin: adapter::AdapterOrigin) -> Self {
        match origin {
            adapter::AdapterOrigin::Own => Self::Own,
            adapter::AdapterOrigin::Included(adapter) => Self::Included {
                adapter: adapter.into(),
            },
            adapter::AdapterOrigin::Package(identifier) => Self::Package {
                identifier: identifier.0,
            },
        }
    }
}
