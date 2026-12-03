mod command;
mod detail;
mod fresh;
mod inbox;
mod introduction;
mod limit;
mod live;
mod menu;
mod panel;
mod peek;
mod preview;
mod progress;
mod reply;
mod request;
mod toast;

use blossom_application::mode;
use command::CommandBar;
pub(crate) use inbox::InboxSubject;
use live::LiveSession;
pub(crate) use panel::Panel;
use toast::Toast;

#[derive(uniffi::Enum)]
pub enum Mode {
    Hidden,
    Idle,
    Live { session: LiveSession },
    Toast { toast: Toast },
    Panel { panel: Panel },
    Command { bar: CommandBar },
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
            mode::Mode::Command(bar) => Self::Command { bar: bar.into() },
        }
    }
}
