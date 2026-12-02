use blossom_infrastructure::catalog::{check, is_version};
use blossom_protocol::catalog::{
    CATALOG_VERSION, CatalogAdapter, CatalogEntry, CatalogIndex, Revocation,
};

use crate::failure::said;

pub(crate) fn assemble(
    entries: Vec<CatalogEntry>,
    adapters: Vec<CatalogAdapter>,
    previous: Option<&CatalogIndex>,
    revoked: Vec<Revocation>,
    commit: String,
) -> Result<CatalogIndex, Vec<String>> {
    let mut problems: Vec<String> = Vec::new();
    if let Some(previous) = previous {
        problems.extend(
            previous
                .revoked
                .iter()
                .filter(|kept| !revoked.iter().any(|revocation| revocation.sha256 == kept.sha256))
                .map(|dropped| {
                    format!(
                        "revoked.json no longer revokes {} {} ({}), which was revoked before: a revocation is never taken back",
                        dropped.identifier, dropped.version, dropped.sha256
                    )
                }),
        );
    }
    for entry in &entries {
        let published = previous.and_then(|previous| {
            previous
                .plugins
                .iter()
                .find(|published| published.identifier == entry.identifier)
                .map(|published| (published.version.as_str(), published.sha256.as_str()))
        });
        problems.extend(refusal(
            (&entry.identifier, &entry.version, &entry.sha256),
            published,
            &revoked,
        ));
    }
    for adapter in &adapters {
        let published = previous.and_then(|previous| {
            previous
                .adapters
                .iter()
                .find(|published| published.identifier == adapter.identifier)
                .map(|published| (published.version.as_str(), published.sha256.as_str()))
        });
        problems.extend(
            refusal(
                (&adapter.identifier, &adapter.version, &adapter.sha256),
                published,
                &revoked,
            )
            .map(|problem| format!("the adapter {problem}")),
        );
    }
    let index = CatalogIndex {
        catalog_version: CATALOG_VERSION,
        sequence: previous.map_or(1, |previous| previous.sequence + 1),
        commit,
        plugins: entries,
        adapters,
        revoked,
    };
    if problems.is_empty() {
        let written = serde_json::to_vec(&index).map_err(|error| vec![error.to_string()])?;
        if let Err(failure) = check(&written) {
            problems.push(format!(
                "Blossom would refuse the index: {}",
                said(&failure)
            ));
        }
    }
    match problems.is_empty() {
        true => Ok(index),
        false => Err(problems),
    }
}

fn refusal(
    (name, version, sha256): (&str, &str, &str),
    published: Option<(&str, &str)>,
    revoked: &[Revocation],
) -> Option<String> {
    if !is_version(version) {
        return Some(format!(
            "{name} has the version {version}, which is not three whole numbers joined by dots"
        ));
    }
    if let Some(revocation) = revoked
        .iter()
        .find(|revocation| revocation.sha256 == sha256)
    {
        return Some(format!(
            "{name} {version} builds {sha256}, which is revoked: {}",
            revocation.reason
        ));
    }
    let (published_version, published_sha256) = published?;
    match numbers(version).cmp(&numbers(published_version)) {
        std::cmp::Ordering::Less => Some(format!(
            "{name} goes back from {published_version} to {version}: a version only grows"
        )),
        std::cmp::Ordering::Equal if published_sha256 != sha256 => Some(format!(
            "{name} {version} was published as {published_sha256} and now builds {sha256}: a published version never changes, so give {name} a new version"
        )),
        _ => None,
    }
}

fn numbers(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| part.parse().unwrap_or(u64::MAX))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::{adapter, entry, revocation};

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn published(entries: Vec<CatalogEntry>, revoked: Vec<Revocation>) -> CatalogIndex {
        assemble(entries, Vec::new(), None, revoked, COMMIT.to_owned()).unwrap()
    }

    #[test]
    fn the_first_publication_has_the_sequence_one() {
        let index = published(vec![entry("status", "0.1.0", b"status")], Vec::new());

        assert_eq!(index.sequence, 1);
        assert_eq!(index.catalog_version, CATALOG_VERSION);
    }

    #[test]
    fn each_publication_follows_the_last_one() {
        let first = published(vec![entry("status", "0.1.0", b"status")], Vec::new());

        let next = assemble(
            vec![entry("status", "0.2.0", b"status two")],
            Vec::new(),
            Some(&first),
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap();

        assert_eq!(next.sequence, 2);
    }

    #[test]
    fn a_published_version_that_would_build_other_bytes_fails_the_build() {
        let first = published(vec![entry("status", "0.1.0", b"status")], Vec::new());

        let problems = assemble(
            vec![entry("status", "0.1.0", b"status rebuilt")],
            Vec::new(),
            Some(&first),
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap_err();

        assert!(problems[0].contains("never changes"), "{problems:?}");
    }

    #[test]
    fn the_same_version_with_the_same_bytes_is_published_again() {
        let first = published(vec![entry("status", "0.1.0", b"status")], Vec::new());

        let next = assemble(
            vec![entry("status", "0.1.0", b"status")],
            Vec::new(),
            Some(&first),
            Vec::new(),
            COMMIT.to_owned(),
        );

        assert!(next.is_ok());
    }

    #[test]
    fn a_version_that_goes_back_fails_the_build() {
        let first = published(vec![entry("status", "0.10.0", b"status")], Vec::new());

        let problems = assemble(
            vec![entry("status", "0.9.0", b"status old")],
            Vec::new(),
            Some(&first),
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap_err();

        assert!(problems[0].contains("goes back"), "{problems:?}");
    }

    #[test]
    fn a_revocation_is_never_taken_back() {
        let withdrawn = revocation("status", "0.1.0", b"status");
        let first = published(Vec::new(), vec![withdrawn]);

        let problems = assemble(
            Vec::new(),
            Vec::new(),
            Some(&first),
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap_err();

        assert!(problems[0].contains("never taken back"), "{problems:?}");
    }

    #[test]
    fn a_module_that_is_revoked_is_not_listed() {
        let problems = assemble(
            vec![entry("status", "0.1.0", b"status")],
            Vec::new(),
            None,
            vec![revocation("status", "0.1.0", b"status")],
            COMMIT.to_owned(),
        )
        .unwrap_err();

        assert!(problems[0].contains("is revoked"), "{problems:?}");
    }

    #[test]
    fn an_entry_blossom_would_refuse_fails_the_build() {
        for change in [
            |entry: &mut CatalogEntry| entry.identifier = "../status".to_owned(),
            |entry: &mut CatalogEntry| entry.version = "1.0".to_owned(),
            |entry: &mut CatalogEntry| entry.display_name = "Status\u{202e}".to_owned(),
        ] {
            let mut hostile = entry("status", "0.1.0", b"status");
            change(&mut hostile);

            assert!(
                assemble(
                    vec![hostile],
                    Vec::new(),
                    None,
                    Vec::new(),
                    COMMIT.to_owned()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn an_adapter_keeps_the_rules_of_a_version_as_a_plugin_does() {
        let first = assemble(
            Vec::new(),
            vec![adapter("claude", "0.2.0", &[(".claude/settings.json", "{}")]).entry],
            None,
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap();
        let next = |version: &str, hooks: &str| {
            assemble(
                Vec::new(),
                vec![adapter("claude", version, &[(".claude/settings.json", hooks)]).entry],
                Some(&first),
                Vec::new(),
                COMMIT.to_owned(),
            )
        };

        assert!(next("0.2.0", "{}").is_ok());
        assert!(next("0.3.0", "{\"hooks\":{}}").is_ok());
        let changed = next("0.2.0", "{\"hooks\":{}}").unwrap_err();
        assert!(changed[0].contains("never changes"), "{changed:?}");
        let older = next("0.1.0", "{}").unwrap_err();
        assert!(older[0].contains("goes back"), "{older:?}");
    }

    #[test]
    fn a_revoked_package_or_one_blossom_would_refuse_fails_the_build() {
        let claude = adapter("claude", "0.1.0", &[(".claude/settings.json", "{}")]);
        let withdrawn = Revocation {
            sha256: claude.entry.sha256.clone(),
            identifier: "claude".to_owned(),
            version: "0.1.0".to_owned(),
            reason: "It kept the prompts.".to_owned(),
        };
        let revoked = assemble(
            Vec::new(),
            vec![claude.entry.clone()],
            None,
            vec![withdrawn],
            COMMIT.to_owned(),
        )
        .unwrap_err();
        assert!(revoked[0].contains("is revoked"), "{revoked:?}");

        for change in [
            |entry: &mut CatalogAdapter| entry.hooks[0].target = "../.zshrc".to_owned(),
            |entry: &mut CatalogAdapter| entry.identifier = "../claude".to_owned(),
            |entry: &mut CatalogAdapter| {
                entry.kind = blossom_protocol::catalog::CatalogKind::Module
            },
        ] {
            let mut hostile = claude.entry.clone();
            change(&mut hostile);
            assert!(
                assemble(
                    Vec::new(),
                    vec![hostile],
                    None,
                    Vec::new(),
                    COMMIT.to_owned()
                )
                .is_err()
            );
        }
    }
}
