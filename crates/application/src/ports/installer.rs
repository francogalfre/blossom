use super::{AdapterPackages, EventSink};
use crate::package::PackageTask;

pub trait PackageInstaller: AdapterPackages {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: PackageTask);
}
