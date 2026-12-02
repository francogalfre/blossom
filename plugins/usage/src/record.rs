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
    model: Option<String>,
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
    cache_creation: Option<Creation>,
}

#[derive(Clone, Copy, Default, Deserialize)]
struct Creation {
    #[serde(default)]
    ephemeral_5m_input_tokens: u64,
    #[serde(default)]
    ephemeral_1h_input_tokens: u64,
}

impl Record {
    pub(crate) fn timestamp(&self) -> Option<&str> {
        self.timestamp.as_deref()
    }

    pub(crate) fn tokens(&self) -> Option<Tokens> {
        let counts = self.message.as_ref()?.usage?;
        let creation = counts.cache_creation.unwrap_or_default();
        Some(Tokens {
            input: counts.input_tokens,
            output: counts.output_tokens,
            cache_read: counts.cache_read_input_tokens,
            cache_written: counts.cache_creation_input_tokens,
            cache_written_short: creation.ephemeral_5m_input_tokens,
            cache_written_long: creation.ephemeral_1h_input_tokens,
        })
    }

    pub(crate) fn model(&self) -> Option<&str> {
        self.message.as_ref()?.model.as_deref()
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
