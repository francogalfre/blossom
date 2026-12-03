mod command;
mod content;
mod detail;
mod fresh;
mod inbox;
mod introduction;
mod limit;
mod live;
mod menu;
mod panel;
mod peek;
mod plugin;
mod reply;
mod request;
mod stage;
mod summary;
#[cfg(test)]
mod tests;
mod toast;

pub use command::{CommandBar, CommandGroup, CommandGroupKind, CommandResult};
pub use content::ToastContent;
pub use detail::SessionDetail;
pub use fresh::{OfferedAgent, OfferedFolder, ShownMadeWorktree, ShownNewSession};
pub use inbox::{Inbox, InboxMatter, InboxRow};
pub use introduction::{IntroducedAgent, Introduction};
pub use limit::ShownLimit;
pub use live::LiveSession;
pub use menu::Menu;
pub use panel::Panel;
pub use peek::{
    ActivityLine, Peek, PeekEntry, PeekGroup, PeekLimits, PeekListing, PeekProject, ProjectMember,
    ProjectRow, SessionRow, ShownRenaming,
};
pub use plugin::ShownPluginPanel;
pub use reply::ShownReply;
pub use request::ShownRequest;
pub use stage::CurrentStage;
pub use summary::ProjectSummary;
pub use toast::ShownToast;

use crate::state::{NotchState, PanelForm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Hidden,
    Idle,
    Live(LiveSession),
    Toast(ShownToast),
    Panel(Panel),
    Command(CommandBar),
}

impl From<&NotchState> for Mode {
    fn from(state: &NotchState) -> Self {
        if let Some(PanelForm::Command(search)) = &state.panel {
            return Self::Command(CommandBar::project(state, search));
        }
        if let Some(panel) = Panel::open(state) {
            return Self::Panel(panel);
        }
        if state.is_concealed() {
            return Self::Hidden;
        }
        if let Some(toast) = ShownToast::first(state) {
            return Self::Toast(toast);
        }
        LiveSession::promoted(state).map_or(Self::Idle, Self::Live)
    }
}

impl Mode {
    pub fn keeps_the_keys_where_the_panel_was(&self) -> bool {
        match self {
            Self::Panel(Panel::Detail(_)) => true,
            Self::Panel(Panel::Peek(peek)) => !peek.has_opened_by_itself,
            Self::Panel(Panel::Plugin(panel)) => !panel.has_opened_by_itself,
            _ => false,
        }
    }
}
