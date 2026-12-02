mod holders;

pub use holders::GrantHolders;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grant {
    Network(String),
    Sending(String),
    Token(String),
    SendingWithToken(String),
    File(String),
    Folder(String),
    Alerts,
}
