use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use crate::limits::LimitWindow;
use crate::plugin::{Alert, PluginIdentifier};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastSubject {
    Session(SessionIdentifier),
    Alert {
        plugin: PluginIdentifier,
        alert: Alert,
    },
    Limit {
        agent_identifier: AgentIdentifier,
        window: LimitWindow,
    },
    Automation,
}
