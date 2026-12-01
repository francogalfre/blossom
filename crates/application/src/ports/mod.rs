mod adapter;
mod catalog;
mod plugin;
mod storage;

pub use adapter::{AdapterHost, EventSink};
pub use catalog::CatalogSource;
pub use plugin::PluginHost;
pub use storage::{ConfigurationStore, NotSaved, StorageError};
