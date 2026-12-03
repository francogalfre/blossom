use super::EventSink;
use crate::worktree::WorktreeTask;

pub trait Worktrees: Send + Sync {
    fn start(&self, sink: EventSink);

    fn perform(&self, task: WorktreeTask);
}
