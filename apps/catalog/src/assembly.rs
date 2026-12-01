use blossom_infrastructure::catalog::{check, is_version};
use blossom_protocol::catalog::{CATALOG_VERSION, CatalogEntry, CatalogIndex, Revocation};

use crate::failure::said;

pub(crate) fn assemble(
    entries: Vec<CatalogEntry>,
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
        problems.extend(refusal(entry, previous, &revoked));
    }
    let index = CatalogIndex {
        catalog_version: CATALOG_VERSION,
        sequence: previous.map_or(1, |previous| previous.sequence + 1),
        commit,
        plugins: entries,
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
    entry: &CatalogEntry,
    previous: Option<&CatalogIndex>,
    revoked: &[Revocation],
) -> Option<String> {
    let name = &entry.identifier;
    if !is_version(&entry.version) {
        return Some(format!(
            "{name} has the version {}, which is not three whole numbers joined by dots",
            entry.version
        ));
    }
    if let Some(revocation) = revoked
        .iter()
        .find(|revocation| revocation.sha256 == entry.sha256)
    {
        return Some(format!(
            "{name} {} builds the module {}, which is revoked: {}",
            entry.version, entry.sha256, revocation.reason
        ));
    }
    let published = previous?
        .plugins
        .iter()
        .find(|published| &published.identifier == name)?;
    let order = numbers(&entry.version).cmp(&numbers(&published.version));
    match order {
        std::cmp::Ordering::Less => Some(format!(
            "{name} goes back from {} to {}: a version only grows",
            published.version, entry.version
        )),
        std::cmp::Ordering::Equal if published.sha256 != entry.sha256 => Some(format!(
            "{name} {} was published as {} and now builds {}: a published version never changes, so give {name} a new version",
            entry.version, published.sha256, entry.sha256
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
    use crate::fixture::{entry, revocation};

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn published(entries: Vec<CatalogEntry>, revoked: Vec<Revocation>) -> CatalogIndex {
        assemble(entries, None, revoked, COMMIT.to_owned()).unwrap()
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

        let problems =
            assemble(Vec::new(), Some(&first), Vec::new(), COMMIT.to_owned()).unwrap_err();

        assert!(problems[0].contains("never taken back"), "{problems:?}");
    }

    #[test]
    fn a_module_that_is_revoked_is_not_listed() {
        let problems = assemble(
            vec![entry("status", "0.1.0", b"status")],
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

            assert!(assemble(vec![hostile], None, Vec::new(), COMMIT.to_owned()).is_err());
        }
    }
}
