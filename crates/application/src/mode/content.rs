use std::time::Duration;

use blossom_domain::agent::AgentIdentity;
use blossom_domain::logo::Logo;

use super::ShownLimit;
use crate::plugin::{Alert, PluginIdentifier};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastContent {
    Session {
        agent: AgentIdentity,
        line: Option<String>,
        stage: Option<String>,
        is_run: bool,
        worked: Option<Duration>,
    },
    Alert {
        plugin: PluginIdentifier,
        display_name: String,
        logo: Option<Logo>,
        alert: Alert,
    },
    Limit {
        agent: AgentIdentity,
        limit: ShownLimit,
    },
    Automation,
}
