use blossom_application::configuration;

use crate::connection::IncludedAdapter;

#[derive(uniffi::Enum)]
pub enum AdapterOrigin {
    Own,
    Included { adapter: IncludedAdapter },
}

impl From<configuration::AdapterOrigin> for AdapterOrigin {
    fn from(origin: configuration::AdapterOrigin) -> Self {
        match origin {
            configuration::AdapterOrigin::Own => Self::Own,
            configuration::AdapterOrigin::Included(adapter) => Self::Included {
                adapter: adapter.into(),
            },
        }
    }
}
