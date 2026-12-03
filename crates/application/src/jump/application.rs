use blossom_domain::session::Terminal;

const TERMINAL: &str = "com.apple.Terminal";
const ITERM: &str = "com.googlecode.iterm2";
const GHOSTTY: &str = "com.mitchellh.ghostty";
const WEZTERM: &str = "com.github.wez.wezterm";
const KITTY: &str = "net.kovidgoyal.kitty";
const ZED: &str = "dev.zed.Zed";
pub(super) const T3_CODE: &str = "com.t3tools.t3code";
pub(super) const ORCA: &str = "com.stablyai.orca";
const EDITORS: [&str; 7] = [
    "com.microsoft.VSCode",
    "com.microsoft.VSCodeInsiders",
    "com.todesktop.230313mzl4w4u92",
    "com.exafunction.windsurf",
    "com.google.antigravity",
    ZED,
    "dev.zed.Zed-Preview",
];
const PROGRAMS: [(&str, &str); 6] = [
    ("Apple_Terminal", TERMINAL),
    ("iTerm.app", ITERM),
    ("ghostty", GHOSTTY),
    ("WezTerm", WEZTERM),
    ("t3code", T3_CODE),
    ("Orca", ORCA),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TerminalApplication {
    Terminal,
    Iterm,
    Ghostty,
    Wezterm,
    Kitty,
    Editor { bundle_identifier: String },
    Other { bundle_identifier: String },
    Unknown,
}

impl TerminalApplication {
    pub(super) fn of(terminal: &Terminal) -> Self {
        let named = terminal.bundle_identifier.as_deref().or_else(|| {
            let program = terminal.program.as_deref()?;
            PROGRAMS
                .iter()
                .find(|(name, _)| *name == program)
                .map(|(_, bundle_identifier)| *bundle_identifier)
        });
        let guessed = named.or_else(|| {
            if terminal.is_zed {
                Some(ZED)
            } else if terminal.kitty_window.is_some() {
                Some(KITTY)
            } else if terminal.wezterm_pane.is_some() {
                Some(WEZTERM)
            } else {
                None
            }
        });
        match guessed {
            Some(TERMINAL) => Self::Terminal,
            Some(ITERM) => Self::Iterm,
            Some(GHOSTTY) => Self::Ghostty,
            Some(WEZTERM) => Self::Wezterm,
            Some(KITTY) => Self::Kitty,
            Some(bundle_identifier) if EDITORS.contains(&bundle_identifier) => Self::Editor {
                bundle_identifier: bundle_identifier.to_owned(),
            },
            Some(bundle_identifier) => Self::Other {
                bundle_identifier: bundle_identifier.to_owned(),
            },
            None => Self::Unknown,
        }
    }

    pub(super) fn bundle_identifier(&self) -> Option<String> {
        match self {
            Self::Terminal => Some(TERMINAL.to_owned()),
            Self::Iterm => Some(ITERM.to_owned()),
            Self::Ghostty => Some(GHOSTTY.to_owned()),
            Self::Wezterm => Some(WEZTERM.to_owned()),
            Self::Kitty => Some(KITTY.to_owned()),
            Self::Editor { bundle_identifier } | Self::Other { bundle_identifier } => {
                Some(bundle_identifier.clone())
            }
            Self::Unknown => None,
        }
    }
}
