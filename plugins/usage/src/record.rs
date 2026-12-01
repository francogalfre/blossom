use serde::Deserialize;

use crate::tokens::Tokens;

#[derive(Deserialize)]
pub(crate) struct Record {
    timestamp: Option<String>,
    #[serde(rename = "requestId")]
    request_identifier: Option<String>,
    cwd: Option<String>,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    usage: Option<Tokens>,
}

impl Record {
    pub(crate) fn is_of(&self, day: &str) -> bool {
        self.timestamp
            .as_deref()
            .is_some_and(|timestamp| timestamp.starts_with(day))
    }

    pub(crate) fn tokens(&self) -> Option<Tokens> {
        self.message.as_ref()?.usage
    }

    pub(crate) fn key(&self) -> Option<(String, String)> {
        let message = self.message.as_ref()?.id.clone()?;
        Some((message, self.request_identifier.clone()?))
    }

    pub(crate) fn project(&self) -> Option<&str> {
        self.cwd
            .as_deref()?
            .rsplit('/')
            .find(|component| !component.is_empty())
    }
}
