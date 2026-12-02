use blossom_ledger::Tokens;
use serde::Deserialize;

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
    usage: Option<Counts>,
}

#[derive(Clone, Copy, Deserialize)]
struct Counts {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
}

impl Record {
    pub(crate) fn timestamp(&self) -> Option<&str> {
        self.timestamp.as_deref()
    }

    pub(crate) fn tokens(&self) -> Option<Tokens> {
        let counts = self.message.as_ref()?.usage?;
        Some(Tokens {
            input: counts.input_tokens,
            output: counts.output_tokens,
            cache_read: counts.cache_read_input_tokens,
            cache_written: counts.cache_creation_input_tokens,
        })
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
