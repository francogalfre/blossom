#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Introduction {
    Awaited,
    Received,
    Overdue,
}
