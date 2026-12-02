use blossom_plugin::settings;

pub(crate) const WITHIN: &str = "within";
const MAXIMUM_ENTRIES: usize = 5;
const MAXIMUM_OWNER_LENGTH: usize = 39;
const MAXIMUM_NAME_LENGTH: usize = 100;

pub(crate) enum Scope {
    Everywhere,
    Within(Vec<String>),
    Unusable,
}

impl Scope {
    pub(crate) fn chosen() -> Self {
        let within = settings::values()
            .ok()
            .and_then(|mut values| values.remove(WITHIN))
            .unwrap_or_default();
        if within.trim().is_empty() {
            return Self::Everywhere;
        }
        let qualifiers: Vec<String> = within
            .split_whitespace()
            .filter_map(|entry| {
                if is_owner(entry) {
                    Some(format!("user:{entry}"))
                } else if is_repository(entry) {
                    Some(format!("repo:{entry}"))
                } else {
                    None
                }
            })
            .take(MAXIMUM_ENTRIES)
            .collect();
        match qualifiers.is_empty() {
            true => Self::Unusable,
            false => Self::Within(qualifiers),
        }
    }
}

pub(crate) fn is_repository(repository: &str) -> bool {
    let Some((owner, name)) = repository.split_once('/') else {
        return false;
    };
    let is_name = (1..=MAXIMUM_NAME_LENGTH).contains(&name.len())
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    is_owner(owner) && is_name
}

fn is_owner(owner: &str) -> bool {
    (1..=MAXIMUM_OWNER_LENGTH).contains(&owner.len())
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
