mod panel;
mod request;
mod toast;

use blossom_application::mode;
use panel::Panel;
use toast::Toast;

use crate::stage::CurrentStage;
use crate::tile::Tile;

#[derive(uniffi::Enum)]
pub enum Mode {
    Hidden,
    Idle,
    Live {
        agent: Tile,
        stage: Option<CurrentStage>,
    },
    Toast {
        toast: Toast,
    },
    Panel {
        panel: Panel,
    },
}

impl From<mode::Mode> for Mode {
    fn from(mode: mode::Mode) -> Self {
        match mode {
            mode::Mode::Hidden => Self::Hidden,
            mode::Mode::Idle => Self::Idle,
            mode::Mode::Live(session) => Self::Live {
                agent: session.agent.into(),
                stage: session.stage.map(CurrentStage::from),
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
