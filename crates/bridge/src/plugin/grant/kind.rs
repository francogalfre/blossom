#[derive(uniffi::Enum)]
pub enum PluginGrantKind {
    Network,
    Sending,
    Token,
    SendingWithToken,
    File,
    Folder,
    Alerts,
}
