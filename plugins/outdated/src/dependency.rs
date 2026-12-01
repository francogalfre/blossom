use std::collections::BTreeMap;

use blossom_plugin::Refusal;
use serde::Deserialize;

use crate::listed::Listed;

const LONGEST_NAME: usize = 214;
pub(crate) const LONGEST_VERSION: usize = 32;
const RANGE_PREFIXES: [char; 3] = ['^', '~', '='];
const ARCHIVES: [&str; 2] = [".tgz", ".tar"];

pub(crate) struct Dependency {
    pub(crate) name: String,
    pub(crate) wanted: String,
    pub(crate) major: Option<u64>,
}

#[derive(Deserialize)]
struct Package {
    #[serde(default)]
    dependencies: Listed,
    #[serde(default, rename = "devDependencies")]
    development: Listed,
}

impl Dependency {
    pub(crate) fn all_of(package: &str) -> Result<Vec<Self>, Refusal> {
        let Package {
            dependencies,
            development,
        } = serde_json::from_str(package).map_err(|_| Refusal::Failed)?;
        if dependencies.is_cut || development.is_cut {
            return Err(Refusal::TooLarge);
        }
        let ranges: BTreeMap<String, String> = development
            .entries
            .into_iter()
            .chain(dependencies.entries)
            .collect();
        Ok(ranges
            .into_iter()
            .map(|(name, wanted)| Self {
                major: is_public(&name).then(|| major(&wanted)).flatten(),
                name,
                wanted,
            })
            .collect())
    }

    pub(crate) fn can_be_checked(&self) -> bool {
        self.major.is_some()
    }
}

pub(crate) fn major(version: &str) -> Option<u64> {
    let version = version.trim();
    if version.len() > LONGEST_VERSION {
        return None;
    }
    let version = version.strip_prefix(RANGE_PREFIXES).unwrap_or(version);
    let version = version.strip_prefix('v').unwrap_or(version);
    let is_plain = version.chars().all(|character| {
        character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '+' | '*')
    });
    let is_an_archive = ARCHIVES
        .iter()
        .any(|archive| version.to_ascii_lowercase().contains(archive));
    let major = version.split('.').next().unwrap_or_default();
    let is_a_number = !major.is_empty() && major.bytes().all(|byte| byte.is_ascii_digit());
    (is_plain && !is_an_archive && is_a_number)
        .then(|| major.parse().ok())
        .flatten()
}

fn is_public(name: &str) -> bool {
    let is_allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let starts_well = name.bytes().next().is_some_and(is_allowed);
    starts_well
        && name.len() <= LONGEST_NAME
        && name
            .bytes()
            .all(|byte| is_allowed(byte) || matches!(byte, b'-' | b'.' | b'_'))
}
