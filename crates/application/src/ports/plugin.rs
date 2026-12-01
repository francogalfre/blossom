use super::EventSink;
use crate::plugin::{PluginIdentifier, PluginTask, Secret};

pub trait PluginHost: Send + Sync {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: PluginTask);

    fn keep_credential(&self, plugin: &PluginIdentifier, host: &str, secret: &Secret) -> bool;
}
