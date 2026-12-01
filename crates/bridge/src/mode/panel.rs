use blossom_application::mode;

use super::request::ShownRequest;

#[derive(uniffi::Enum)]
pub enum Panel {
    Peek,
    Request { request: Box<ShownRequest> },
    Detail,
}

impl From<mode::Panel> for Panel {
    fn from(panel: mode::Panel) -> Self {
        match panel {
            mode::Panel::Peek => Self::Peek,
            mode::Panel::Request(request) => Self::Request {
                request: Box::new((*request).into()),
            },
            mode::Panel::Detail(_) => Self::Detail,
        }
    }
}
