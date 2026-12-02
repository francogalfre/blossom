use super::EventSink;
use crate::connection::ConnectionTask;

pub trait Connections: Send + Sync {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: ConnectionTask);
}
