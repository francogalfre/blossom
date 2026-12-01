mod adapter;
mod plugin;
mod storage;

pub use adapter::{AdapterHost, EventSink};
pub use plugin::PluginHost;
pub use storage::{ConfigurationStore, NotSaved, StorageError};
