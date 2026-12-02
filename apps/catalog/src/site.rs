use std::fmt;
use std::time::Duration;

use ureq::{Agent, Error};

const ADDRESS: &str = "https://galfrevn.github.io/blossom/";
const VARIABLE: &str = "BLOSSOM_CATALOG";
const SECURE: &str = "https://";
const LOCAL: [&str; 2] = ["http://127.0.0.1:", "http://localhost:"];
const USER_AGENT: &str = "blossom-catalog";
const TIME: Duration = Duration::from_secs(60);
const FOUND: u16 = 200;
const NOT_FOUND: u16 = 404;

pub(crate) struct Site {
    base: String,
    is_local: bool,
}

impl Site {
    pub(crate) fn of_this_repository() -> Result<Self, String> {
        let text = std::env::var(VARIABLE).unwrap_or_else(|_| ADDRESS.to_owned());
        Self::at(&text)
    }

    pub(crate) fn at(text: &str) -> Result<Self, String> {
        let is_local = LOCAL.iter().any(|prefix| text.starts_with(prefix));
        if !is_local && !text.starts_with(SECURE) {
            return Err(format!(
                "{VARIABLE} is {text}, which is neither an address in https nor one in http on this machine"
            ));
        }
        Ok(Self {
            base: format!("{}/", text.trim_end_matches('/')),
            is_local,
        })
    }

    pub(crate) fn fetch(&self, path: &str, limit: u64) -> Result<Option<Vec<u8>>, String> {
        let address = format!("{}{path}", self.base);
        let configuration = Agent::config_builder()
            .max_redirects(0)
            .https_only(!self.is_local)
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .timeout_global(Some(TIME))
            .build();
        let agent: Agent = configuration.into();
        let mut response = agent
            .get(&address)
            .call()
            .map_err(|error| format!("{address} could not be reached: {error}"))?;
        match response.status().as_u16() {
            FOUND => response
                .body_mut()
                .with_config()
                .limit(limit)
                .read_to_vec()
                .map(Some)
                .map_err(|error| match error {
                    Error::BodyExceedsLimit(_) => {
                        format!("{address} is larger than the {limit} bytes it may be")
                    }
                    error => format!("{address} could not be read: {error}"),
                }),
            NOT_FOUND => Ok(None),
            status => Err(format!("{address} answered with the status {status}")),
        }
    }
}

impl fmt::Display for Site {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.base)
    }
}
