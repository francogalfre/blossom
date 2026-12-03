use blossom_application::mode;

use super::limit::PlanLimit;
use crate::ear::Badge;
use crate::plugin::PluginTile;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Toast {
    pub identifier: u64,
    pub arrival: u64,
    pub hold_milliseconds: u64,
    pub is_held: bool,
    pub content: ToastContent,
    #[uniffi(default = None)]
    pub reply_session_identifier: Option<String>,
}

#[derive(uniffi::Enum)]
pub enum ToastContent {
    Session {
        agent: Tile,
        badge: Badge,
        line: Option<String>,
        stage: Option<String>,
        is_run: bool,
        worked_seconds: Option<u64>,
    },
    Alert {
        plugin_identifier: String,
        tile: PluginTile,
        title: String,
        detail: Option<String>,
    },
    Limit {
        agent: Tile,
        limit: PlanLimit,
    },
    Automation,
}

impl From<mode::ShownToast> for Toast {
    fn from(toast: mode::ShownToast) -> Self {
        let content = match toast.content {
            mode::ToastContent::Session {
                agent,
                line,
                stage,
                is_run,
                worked,
            } => ToastContent::Session {
                agent: agent.into(),
                badge: toast.kind.into(),
                line,
                stage,
                is_run,
                worked_seconds: worked.map(|worked| worked.as_secs()),
            },
            mode::ToastContent::Alert {
                plugin,
                display_name,
                logo,
                alert,
            } => ToastContent::Alert {
                plugin_identifier: plugin.0,
                tile: PluginTile::named(&display_name, logo.as_ref()),
                title: alert.title,
                detail: alert.detail,
            },
            mode::ToastContent::Limit { agent, limit } => ToastContent::Limit {
                agent: agent.into(),
                limit: limit.into(),
            },
            mode::ToastContent::Automation => ToastContent::Automation,
        };
        Self {
            identifier: toast.identifier.0,
            arrival: toast.arrival.0,
            hold_milliseconds: u64::try_from(toast.hold.as_millis()).unwrap_or(u64::MAX),
            is_held: toast.is_held,
            content,
            reply_session_identifier: toast.reply.map(|session_identifier| session_identifier.0),
        }
    }
}
