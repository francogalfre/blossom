use super::StopReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterActivity {
    Off,
    Starting,
    Idle,
    Active { session_count: usize },
    Stopped(StopReason),
}
