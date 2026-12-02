#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Work {
    Connecting { arguments: Vec<String> },
    Disconnecting,
}
