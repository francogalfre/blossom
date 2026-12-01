use blossom_application::preferences;

#[derive(uniffi::Record)]
pub struct Shortcut {
    pub key: String,
    pub holds_command: bool,
    pub holds_control: bool,
    pub holds_option: bool,
    pub holds_shift: bool,
}

#[uniffi::export]
pub fn can_be_global(shortcut: Shortcut) -> bool {
    preferences::Shortcut::from(shortcut).can_be_global()
}

impl From<preferences::Shortcut> for Shortcut {
    fn from(shortcut: preferences::Shortcut) -> Self {
        Self {
            key: shortcut.key,
            holds_command: shortcut.holds_command,
            holds_control: shortcut.holds_control,
            holds_option: shortcut.holds_option,
            holds_shift: shortcut.holds_shift,
        }
    }
}

impl From<Shortcut> for preferences::Shortcut {
    fn from(shortcut: Shortcut) -> Self {
        Self {
            key: shortcut.key,
            holds_command: shortcut.holds_command,
            holds_control: shortcut.holds_control,
            holds_option: shortcut.holds_option,
            holds_shift: shortcut.holds_shift,
        }
    }
}
