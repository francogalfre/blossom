use blossom_application::mode;

use super::peek::Peek;
use super::request::ShownRequest;

#[derive(uniffi::Enum)]
pub enum Panel {
    Peek { peek: Peek },
    Request { request: Box<ShownRequest> },
    Detail,
}

impl From<mode::Panel> for Panel {
    fn from(panel: mode::Panel) -> Self {
        match panel {
            mode::Panel::Peek(peek) => Self::Peek { peek: peek.into() },
            mode::Panel::Request(request) => Self::Request {
                request: Box::new((*request).into()),
            },
            mode::Panel::Detail(_) => Self::Detail,
        }
    }
}
