use super::EventSink;
use crate::package::PackageTask;

pub trait PackageInstaller: Send + Sync {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: PackageTask);
}
