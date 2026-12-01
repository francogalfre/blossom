#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub key: String,
    pub holds_command: bool,
    pub holds_control: bool,
    pub holds_option: bool,
    pub holds_shift: bool,
}

impl Shortcut {
    pub fn can_be_global(&self) -> bool {
        self.holds_command || self.holds_control || self.holds_option
    }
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

#[cfg(test)]
mod tests {
    use super::Shortcut;

    #[test]
    fn only_a_shortcut_with_command_control_or_option_can_be_global() {
        let bare = Shortcut {
            key: "K".to_owned(),
            holds_command: false,
            holds_control: false,
            holds_option: false,
            holds_shift: true,
        };
        assert!(!bare.can_be_global());
        assert!(Shortcut::default().can_be_global());
        for held in [
            Shortcut {
                holds_command: true,
                ..bare.clone()
            },
            Shortcut {
                holds_control: true,
                ..bare.clone()
            },
        ] {
            assert!(held.can_be_global());
        }
    }
}
