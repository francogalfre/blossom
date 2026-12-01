pub(crate) const HOST: &str = "api.github.com";

pub(crate) struct Tool {
    pub(crate) name: &'static str,
    pub(crate) repository: &'static str,
}

pub(crate) const TOOLS: [Tool; 3] = [
    Tool {
        name: "Claude Code",
        repository: "anthropics/claude-code",
    },
    Tool {
        name: "Codex",
        repository: "openai/codex",
    },
    Tool {
        name: "Gemini CLI",
        repository: "google-gemini/gemini-cli",
    },
];

impl Tool {
    pub(crate) fn address(&self) -> String {
        format!("https://{HOST}/repos/{}/releases/latest", self.repository)
    }
}
