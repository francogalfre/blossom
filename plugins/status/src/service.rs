pub(crate) struct Service {
    pub(crate) name: &'static str,
    pub(crate) host: &'static str,
}

pub(crate) const SERVICES: [Service; 3] = [
    Service {
        name: "GitHub",
        host: "www.githubstatus.com",
    },
    Service {
        name: "Claude",
        host: "status.claude.com",
    },
    Service {
        name: "OpenAI",
        host: "status.openai.com",
    },
];

const STATUS_PATH: &str = "/api/v2/status.json";

impl Service {
    pub(crate) fn address(&self) -> String {
        format!("https://{}{STATUS_PATH}", self.host)
    }

    pub(crate) fn page(&self) -> String {
        format!("https://{}", self.host)
    }
}
