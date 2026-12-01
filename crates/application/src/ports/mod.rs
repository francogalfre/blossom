mod adapter;
mod plugin;
mod storage;

pub use adapter::{AdapterHost, EventSink};
pub use plugin::{PluginDescription, PluginError, PluginHost};
pub use storage::{ConfigurationStore, NotSaved, StorageError};
