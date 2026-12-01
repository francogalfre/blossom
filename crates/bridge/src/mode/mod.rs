mod detail;
mod introduction;
mod live;
mod menu;
mod panel;
mod peek;
mod progress;
mod request;
mod toast;

use blossom_application::mode;
use live::LiveSession;
use panel::Panel;
use toast::Toast;

#[derive(uniffi::Enum)]
pub enum Mode {
    Hidden,
    Idle,
    Live { session: LiveSession },
    Toast { toast: Toast },
    Panel { panel: Panel },
}

impl From<mode::Mode> for Mode {
    fn from(mode: mode::Mode) -> Self {
        match mode {
            mode::Mode::Hidden => Self::Hidden,
            mode::Mode::Idle => Self::Idle,
            mode::Mode::Live(session) => Self::Live {
                session: session.into(),
            },
            mode::Mode::Toast(toast) => Self::Toast {
                toast: toast.into(),
            },
            mode::Mode::Panel(panel) => Self::Panel {
                panel: panel.into(),
            },
        }
    }
}
