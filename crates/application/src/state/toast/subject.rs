use blossom_domain::session::SessionIdentifier;

use crate::plugin::{Alert, PluginIdentifier};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastSubject {
    Session(SessionIdentifier),
    Alert {
        plugin: PluginIdentifier,
        alert: Alert,
    },
}
