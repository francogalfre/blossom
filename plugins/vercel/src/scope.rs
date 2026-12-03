use blossom_second::settings;

pub(crate) const HOST: &str = "api.vercel.com";
pub(crate) const PAGES: &str = "vercel.com";
pub(crate) const TEAM: &str = "team";
pub(crate) const COUNT: &str = "deployments";
pub(crate) const DEFAULT_COUNT: usize = 10;
const MOST_DEPLOYMENTS: usize = 20;
const TEAM_IDENTIFIER_PREFIX: &str = "team_";
const LONGEST_TEAM: usize = 64;

pub(crate) struct Scope {
    pub(crate) count: usize,
    team: Option<String>,
}

impl Scope {
    pub(crate) fn chosen() -> Option<Self> {
        let values = settings::values().unwrap_or_default();
        let count = values
            .get(COUNT)
            .and_then(|count| count.trim().parse::<usize>().ok())
            .filter(|count| (1..=MOST_DEPLOYMENTS).contains(count))
            .unwrap_or(DEFAULT_COUNT);
        let team = match values.get(TEAM).map(|team| team.trim()) {
            None | Some("") => None,
            Some(team) if !is_team(team) => return None,
            Some(team) if team.starts_with(TEAM_IDENTIFIER_PREFIX) => {
                Some(format!("teamId={team}"))
            }
            Some(team) => Some(format!("slug={team}")),
        };
        Some(Self { count, team })
    }

    pub(crate) fn address(&self) -> String {
        let team = self
            .team
            .as_ref()
            .map(|team| format!("&{team}"))
            .unwrap_or_default();
        format!("https://{HOST}/v7/deployments?limit={}{team}", self.count)
    }
}

fn is_team(team: &str) -> bool {
    team.len() <= LONGEST_TEAM
        && team
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}
