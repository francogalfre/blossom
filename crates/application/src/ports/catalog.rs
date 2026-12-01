use super::EventSink;
use crate::catalog::CatalogTask;

pub trait CatalogSource: Send + Sync {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: CatalogTask);
}
