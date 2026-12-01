use super::StopReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterStatus {
    Off,
    Starting,
    Running,
    Stopped(StopReason),
}

impl AdapterStatus {
    pub fn has_process(self) -> bool {
        matches!(self, Self::Starting | Self::Running)
    }
}
