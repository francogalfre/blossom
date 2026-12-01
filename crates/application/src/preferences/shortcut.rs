#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub key: String,
    pub holds_command: bool,
    pub holds_control: bool,
    pub holds_option: bool,
    pub holds_shift: bool,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            key: "Space".to_owned(),
            holds_command: false,
            holds_control: false,
            holds_option: true,
            holds_shift: false,
        }
    }
}
