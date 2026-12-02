#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Network,
    Files,
    SendingWithCredential,
    Alerts,
}
