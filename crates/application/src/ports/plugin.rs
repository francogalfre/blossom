use super::EventSink;
use crate::plugin::PluginTask;

pub trait PluginHost: Send + Sync {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: PluginTask);
}
