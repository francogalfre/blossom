const DEVICE_FOLDER: &str = "/dev/tty";
const LONGEST_DEVICE_NAME: usize = 16;
const MOST_PROCESSES: usize = 16;
const LONGEST_IDENTIFIER: usize = 128;
const LONGEST_SOCKET: usize = 256;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Terminal {
    pub device: Option<String>,
    pub processes: Vec<u32>,
    pub program: Option<String>,
    pub bundle_identifier: Option<String>,
    pub iterm_session: Option<String>,
    pub tmux_socket: Option<String>,
    pub tmux_pane: Option<String>,
    pub wezterm_socket: Option<String>,
    pub wezterm_pane: Option<String>,
    pub kitty_socket: Option<String>,
    pub kitty_window: Option<String>,
    pub zellij_session: Option<String>,
    pub zellij_pane: Option<String>,
    pub cmux_surface: Option<String>,
    pub is_zed: bool,
}

impl Terminal {
    pub fn kept(self) -> Option<Self> {
        let kept = Self {
            device: self.device.filter(|device| is_device(device)),
            processes: self
                .processes
                .into_iter()
                .filter(|process| *process > 0)
                .take(MOST_PROCESSES)
                .collect(),
            program: identifier(self.program),
            bundle_identifier: self.bundle_identifier.filter(|bundle| {
                is_made_of(bundle, LONGEST_IDENTIFIER, |character| {
                    character.is_ascii_alphanumeric() || matches!(character, '.' | '-')
                })
            }),
            iterm_session: identifier(self.iterm_session),
            tmux_socket: socket(self.tmux_socket),
            tmux_pane: identifier(self.tmux_pane),
            wezterm_socket: socket(self.wezterm_socket),
            wezterm_pane: identifier(self.wezterm_pane),
            kitty_socket: socket(self.kitty_socket),
            kitty_window: identifier(self.kitty_window),
            zellij_session: identifier(self.zellij_session),
            zellij_pane: identifier(self.zellij_pane),
            cmux_surface: identifier(self.cmux_surface),
            is_zed: self.is_zed,
        };
        (kept != Self::default()).then_some(kept)
    }
}

fn is_device(device: &str) -> bool {
    device.strip_prefix(DEVICE_FOLDER).is_some_and(|name| {
        is_made_of(name, LONGEST_DEVICE_NAME, |character| {
            character.is_ascii_lowercase() || character.is_ascii_digit()
        })
    })
}

fn identifier(value: Option<String>) -> Option<String> {
    value.filter(|value| {
        is_made_of(value, LONGEST_IDENTIFIER, |character| {
            character.is_ascii_alphanumeric()
                || matches!(
                    character,
                    '.' | '_' | '-' | ':' | '%' | '@' | ',' | '+' | '='
                )
        })
    })
}

fn socket(value: Option<String>) -> Option<String> {
    value.filter(|path| {
        let is_absolute = path.starts_with('/') && !path.split('/').any(|segment| segment == "..");
        is_absolute
            && is_made_of(path, LONGEST_SOCKET, |character| {
                character.is_ascii_alphanumeric()
                    || matches!(character, '/' | '.' | '_' | '-' | '@' | ',' | '+' | '=')
            })
    })
}

fn is_made_of(value: &str, longest: usize, is_allowed: impl Fn(char) -> bool) -> bool {
    (1..=longest).contains(&value.len()) && value.chars().all(is_allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_keeps_what_passes_its_check_and_drops_the_rest() {
        let terminal = Terminal {
            device: Some("/dev/ttys004".to_owned()),
            processes: vec![4821, 0, 4790],
            program: Some("iTerm.app".to_owned()),
            bundle_identifier: Some("com.googlecode.iterm2".to_owned()),
            iterm_session: Some("w0t1p0:6F0E-11".to_owned()),
            tmux_socket: Some("/private/tmp/tmux-501/default".to_owned()),
            tmux_pane: Some("%3".to_owned()),
            wezterm_socket: Some("relative/socket".to_owned()),
            wezterm_pane: Some("12\r\nBlossom-Process: 1".to_owned()),
            kitty_socket: Some("/tmp/../etc/kitty".to_owned()),
            kitty_window: Some("x".repeat(LONGEST_IDENTIFIER + 1)),
            zellij_session: Some(String::new()),
            ..Terminal::default()
        };

        assert_eq!(
            terminal.kept(),
            Some(Terminal {
                device: Some("/dev/ttys004".to_owned()),
                processes: vec![4821, 4790],
                program: Some("iTerm.app".to_owned()),
                bundle_identifier: Some("com.googlecode.iterm2".to_owned()),
                iterm_session: Some("w0t1p0:6F0E-11".to_owned()),
                tmux_socket: Some("/private/tmp/tmux-501/default".to_owned()),
                tmux_pane: Some("%3".to_owned()),
                ..Terminal::default()
            })
        );
    }

    #[test]
    fn a_device_is_a_terminal_device_and_nothing_else() {
        for device in ["/dev/disk0", "/dev/ttys004/../disk0", "ttys004", "/dev/tty"] {
            let terminal = Terminal {
                device: Some(device.to_owned()),
                ..Terminal::default()
            };

            assert_eq!(terminal.kept(), None, "{device}");
        }
    }

    #[test]
    fn a_terminal_with_nothing_left_is_no_terminal() {
        assert_eq!(Terminal::default().kept(), None);
        let terminal = Terminal {
            processes: vec![0],
            bundle_identifier: Some("com.apple.Terminal;open".to_owned()),
            ..Terminal::default()
        };
        assert_eq!(terminal.kept(), None);
    }

    #[test]
    fn at_most_sixteen_processes_are_kept() {
        let terminal = Terminal {
            processes: (1..=20).collect(),
            ..Terminal::default()
        };

        assert_eq!(
            terminal.kept().unwrap().processes,
            (1..=16).collect::<Vec<_>>()
        );
    }
}
