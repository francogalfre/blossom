use blossom_plugin::{MAXIMUM_INDICATOR_LENGTH, settings, text};

pub(crate) const HOST: &str = "api.github.com";
pub(crate) const PAGES: &str = "github.com";
pub(crate) const REPOSITORIES: &str = "repositories";
pub(crate) const DEFAULT_REPOSITORIES: &str =
    "anthropics/claude-code openai/codex google-gemini/gemini-cli";
const MAXIMUM_TOOLS: usize = 3;
const MAXIMUM_OWNER_LENGTH: usize = 39;
const MAXIMUM_NAME_LENGTH: usize = 100;
const KNOWN: [(&str, &str); 3] = [
    ("anthropics/claude-code", "Claude Code"),
    ("openai/codex", "Codex"),
    ("google-gemini/gemini-cli", "Gemini CLI"),
];

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Tool {
    pub(crate) name: String,
    pub(crate) repository: String,
}

impl Tool {
    pub(crate) fn chosen() -> Vec<Self> {
        let repositories = settings::values()
            .ok()
            .and_then(|mut values| values.remove(REPOSITORIES))
            .unwrap_or_else(|| DEFAULT_REPOSITORIES.to_owned());
        repositories
            .split_whitespace()
            .filter(|repository| is_repository(repository))
            .take(MAXIMUM_TOOLS)
            .map(|repository| Self {
                name: named(repository),
                repository: repository.to_owned(),
            })
            .collect()
    }

    pub(crate) fn address(&self) -> String {
        format!("https://{HOST}/repos/{}/releases/latest", self.repository)
    }

    pub(crate) fn page(&self) -> String {
        format!("https://{PAGES}/{}/releases/latest", self.repository)
    }
}

fn is_repository(repository: &str) -> bool {
    let Some((owner, name)) = repository.split_once('/') else {
        return false;
    };
    let is_owner = (1..=MAXIMUM_OWNER_LENGTH).contains(&owner.len())
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    let is_name = (1..=MAXIMUM_NAME_LENGTH).contains(&name.len())
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    is_owner && is_name
}

fn named(repository: &str) -> String {
    KNOWN
        .iter()
        .find(|(known, _)| *known == repository)
        .map(|(_, name)| (*name).to_owned())
        .or_else(|| {
            let name = repository.rsplit('/').next()?;
            text::line(name, MAXIMUM_INDICATOR_LENGTH)
        })
        .unwrap_or_else(|| repository.to_owned())
}
