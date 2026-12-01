use blossom_application::mode;

use super::request::ShownRequest;
use crate::stage::Stage;

#[derive(uniffi::Enum)]
pub enum Panel {
    Peek,
    Request {
        request: Box<ShownRequest>,
    },
    Detail {
        stages: Vec<Stage>,
        web_address: Option<String>,
    },
}

impl From<mode::Panel> for Panel {
    fn from(panel: mode::Panel) -> Self {
        match panel {
            mode::Panel::Peek => Self::Peek,
            mode::Panel::Request(request) => Self::Request {
                request: Box::new((*request).into()),
            },
            mode::Panel::Detail {
                stages, address, ..
            } => Self::Detail {
                stages: stages.into_iter().map(Stage::from).collect(),
                web_address: address.map(|address| address.text().to_owned()),
            },
        }
    }
}
