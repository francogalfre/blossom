#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub can_start: bool,
    pub can_prompt: bool,
    pub can_cancel: bool,
}

impl Capabilities {
    pub fn is_none(self) -> bool {
        !self.can_start && !self.can_prompt && !self.can_cancel
    }
}
