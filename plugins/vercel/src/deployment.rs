use blossom_second::{Link, MAXIMUM_LINK_LENGTH, MAXIMUM_TEXT_LENGTH, Row, text};

use crate::answer::Listed;
use crate::scope::PAGES;
use crate::state::State;

const UNNAMED: &str = "Unnamed project";
const PRODUCTION_TARGET: &str = "production";
const PRODUCTION: &str = "Production";
const LONGEST_BRANCH: usize = 96;
const SHORT_COMMIT: usize = 7;
const SECURE_SCHEME: &str = "https://";
const PARENT: &str = "..";
const BRANCHES: [&str; 4] = [
    "githubCommitRef",
    "gitlabCommitRef",
    "bitbucketCommitRef",
    "gitCommitRef",
];
const COMMITS: [&str; 4] = [
    "githubCommitSha",
    "gitlabCommitSha",
    "bitbucketCommitSha",
    "gitCommitSha",
];
const MILLISECONDS_IN_A_SECOND: u64 = 1_000;
const SECONDS_IN_A_MINUTE: u64 = 60;
const SECONDS_IN_AN_HOUR: u64 = 60 * SECONDS_IN_A_MINUTE;
const SECONDS_IN_A_DAY: u64 = 24 * SECONDS_IN_AN_HOUR;
const TOLERATED_AHEAD_SECONDS: u64 = 5 * SECONDS_IN_A_MINUTE;

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Deployment {
    pub(crate) project: String,
    pub(crate) project_identifier: String,
    pub(crate) state: State,
    pub(crate) created_milliseconds: Option<u64>,
    detail: Option<String>,
    inspector: Option<String>,
}

impl Deployment {
    pub(crate) fn of(listed: Listed) -> Self {
        let meta = listed.meta.unwrap_or_default();
        let first = |keys: &[&str]| {
            keys.iter()
                .find_map(|key| meta.get(*key).filter(|value| !value.is_empty()))
        };
        let branch = first(&BRANCHES)
            .and_then(|branch| text::line(branch, MAXIMUM_TEXT_LENGTH))
            .filter(|branch| branch.len() <= LONGEST_BRANCH);
        let commit = first(&COMMITS)
            .filter(|commit| {
                commit.len() >= SHORT_COMMIT && commit.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
            .map(|commit| commit[..SHORT_COMMIT].to_owned());
        let production =
            (listed.target.as_deref() == Some(PRODUCTION_TARGET)).then(|| PRODUCTION.to_owned());
        let parts: Vec<String> = [production, branch, commit].into_iter().flatten().collect();
        Self {
            project: text::line(&listed.name, MAXIMUM_TEXT_LENGTH)
                .unwrap_or_else(|| UNNAMED.to_owned()),
            project_identifier: listed.project_identifier.unwrap_or(listed.name),
            state: State::of(&listed.ready_state),
            created_milliseconds: listed.created,
            detail: (!parts.is_empty()).then(|| parts.join(", ")),
            inspector: listed.inspector.filter(|address| is_page(address)),
        }
    }

    pub(crate) fn link(&self) -> Option<Link> {
        Some(Link {
            label: text::line(
                &format!("Inspect {}, {}", self.project, self.state.label()),
                MAXIMUM_TEXT_LENGTH,
            )?,
            url: self.inspector.clone()?,
        })
    }

    pub(crate) fn row(&self, now_seconds: Option<u64>) -> Row {
        let age = self
            .created_milliseconds
            .zip(now_seconds)
            .and_then(|(created, now)| ago(created / MILLISECONDS_IN_A_SECOND, now));
        Row {
            title: self.project.clone(),
            subtitle: self.detail.clone(),
            value: Some(match age {
                Some(age) => format!("{}, {age}", self.state.label()),
                None => self.state.label().to_owned(),
            }),
            status: self.state.status(),
        }
    }
}

fn is_page(address: &str) -> bool {
    let path = address
        .strip_prefix(SECURE_SCHEME)
        .and_then(|rest| rest.strip_prefix(PAGES))
        .and_then(|rest| rest.strip_prefix('/'));
    path.is_some_and(|path| {
        !path.is_empty()
            && address.len() <= MAXIMUM_LINK_LENGTH
            && path
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_./".contains(&byte))
            && !path.contains(PARENT)
    })
}

fn ago(created_seconds: u64, now_seconds: u64) -> Option<String> {
    if created_seconds > now_seconds.saturating_add(TOLERATED_AHEAD_SECONDS) {
        return None;
    }
    let (count, unit) = match now_seconds.saturating_sub(created_seconds) {
        elapsed if elapsed < SECONDS_IN_A_MINUTE => return Some("just now".to_owned()),
        elapsed if elapsed < SECONDS_IN_AN_HOUR => (elapsed / SECONDS_IN_A_MINUTE, "minute"),
        elapsed if elapsed < SECONDS_IN_A_DAY => (elapsed / SECONDS_IN_AN_HOUR, "hour"),
        elapsed => (elapsed / SECONDS_IN_A_DAY, "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    Some(format!("{count} {unit}{plural} ago"))
}
