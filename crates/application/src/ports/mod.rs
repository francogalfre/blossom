mod adapter;
mod plugin;
mod storage;

pub use adapter::{AdapterError, AdapterHost, EventSink};
pub use plugin::PluginHost;
pub use storage::{ConfigurationStore, StorageError};
