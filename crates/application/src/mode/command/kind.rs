use crate::plugin::PluginDescription;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandGroupKind {
    WaitingForYou,
    Plugin(Box<PluginDescription>),
    Sessions,
    Blossom,
}
