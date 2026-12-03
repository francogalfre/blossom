use blossom_protocol::catalog::{CatalogAdapter, CatalogEntry, CatalogIndex};

pub(crate) fn summary(previous: Option<&CatalogIndex>, next: &CatalogIndex) -> Vec<String> {
    let mut lines = vec![format!(
        "Sequence {}, built from commit {}.",
        next.sequence, next.commit
    )];
    let before: &[CatalogEntry] = previous.map_or(&[], |previous| &previous.plugins);
    for entry in &next.plugins {
        match before.iter().find(|old| old.identifier == entry.identifier) {
            None => {
                lines.push(format!("Adds {} {}.", entry.identifier, entry.version));
                lines.extend(asks(entry, None));
            }
            Some(old) if old.sha256 != entry.sha256 => {
                lines.push(format!(
                    "Changes {} from {} to {}.",
                    entry.identifier, old.version, entry.version
                ));
                lines.extend(asks(entry, Some(old)));
            }
            Some(_) => {}
        }
    }
    for old in before {
        if !next
            .plugins
            .iter()
            .any(|entry| entry.identifier == old.identifier)
        {
            lines.push(format!("Removes {} {}.", old.identifier, old.version));
        }
    }
    let before: &[CatalogAdapter] = previous.map_or(&[], |previous| &previous.adapters);
    for adapter in &next.adapters {
        match before
            .iter()
            .find(|old| old.identifier == adapter.identifier)
        {
            None => {
                lines.push(format!(
                    "Adds the adapter {} {}, for {}, which runs as the user, outside the sandbox.",
                    adapter.identifier, adapter.version, adapter.tool.display_name
                ));
                lines.extend(hooks(adapter, None));
            }
            Some(old) if old.sha256 != adapter.sha256 => {
                lines.push(format!(
                    "Changes the adapter {} from {} to {}.",
                    adapter.identifier, old.version, adapter.version
                ));
                lines.extend(hooks(adapter, Some(old)));
            }
            Some(_) => {}
        }
    }
    for old in before {
        if !next
            .adapters
            .iter()
            .any(|adapter| adapter.identifier == old.identifier)
        {
            lines.push(format!(
                "Removes the adapter {} {}.",
                old.identifier, old.version
            ));
        }
    }
    for revocation in &next.revoked {
        let was_revoked = previous.is_some_and(|previous| {
            previous
                .revoked
                .iter()
                .any(|known| known.sha256 == revocation.sha256)
        });
        if !was_revoked {
            lines.push(format!(
                "Revokes {} {}: {}",
                revocation.identifier, revocation.version, revocation.reason
            ));
        }
    }
    lines
}

fn hooks(adapter: &CatalogAdapter, old: Option<&CatalogAdapter>) -> Vec<String> {
    adapter
        .hooks
        .iter()
        .filter(|hook| old.is_none_or(|old| !old.hooks.contains(hook)))
        .map(move |hook| {
            let (new, other) = installed(&hook.target);
            let what = if old.is_some() { other } else { new };
            format!("  installs {what} into ~/{}", hook.target)
        })
        .chain(
            old.map_or(&[][..], |old| &old.hooks)
                .iter()
                .filter(|hook| !adapter.hooks.iter().any(|kept| kept.target == hook.target))
                .map(|hook| {
                    format!(
                        "  no longer installs {} into ~/{}",
                        installed(&hook.target).0,
                        hook.target
                    )
                }),
        )
        .collect()
}

fn installed(target: &str) -> (&'static str, &'static str) {
    if target.ends_with(".ts") {
        ("a module", "another module")
    } else {
        ("hooks", "other hooks")
    }
}

fn asks(entry: &CatalogEntry, old: Option<&CatalogEntry>) -> Vec<String> {
    let lists = [
        ("the host", &entry.network, old.map(|old| &old.network)),
        ("to send to", &entry.sends, old.map(|old| &old.sends)),
        (
            "to send a token to",
            &entry.sends_with_token,
            old.map(|old| &old.sends_with_token),
        ),
        ("the path", &entry.files, old.map(|old| &old.files)),
        (
            "a folder named",
            &entry.folders,
            old.map(|old| &old.folders),
        ),
        ("the setting", &entry.settings, old.map(|old| &old.settings)),
        (
            "to read the hidden path",
            &entry.hidden,
            old.map(|old| &old.hidden),
        ),
    ];
    lists
        .into_iter()
        .flat_map(|(role, now, before)| {
            now.iter()
                .filter(move |value| before.is_none_or(|before| !before.contains(value)))
                .map(move |value| format!("  asks for {role} {value}"))
        })
        .chain(
            (entry.alerts == Some(true) && old.is_none_or(|old| old.alerts != Some(true)))
                .then(|| "  asks for alerts".to_owned()),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::assemble;
    use crate::fixture::{adapter, entry, revocation};

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn it_says_what_is_added_changed_removed_and_revoked_and_what_more_is_asked() {
        let first = assemble(
            vec![
                entry("status", "0.1.0", b"one"),
                entry("news", "0.1.0", b"news"),
            ],
            Vec::new(),
            None,
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap();
        let mut changed = entry("status", "0.2.0", b"two");
        changed.network.push("api.github.com".to_owned());
        changed.alerts = Some(true);
        let next = assemble(
            vec![changed, entry("todos", "0.1.0", b"todos")],
            Vec::new(),
            Some(&first),
            vec![revocation("status", "0.1.0", b"one")],
            COMMIT.to_owned(),
        )
        .unwrap();

        let lines = summary(Some(&first), &next);

        assert_eq!(
            lines,
            [
                format!("Sequence 2, built from commit {COMMIT}."),
                "Changes status from 0.1.0 to 0.2.0.".to_owned(),
                "  asks for the host api.github.com".to_owned(),
                "  asks for alerts".to_owned(),
                "Adds todos 0.1.0.".to_owned(),
                "  asks for the host www.githubstatus.com".to_owned(),
                "Removes news 0.1.0.".to_owned(),
                "Revokes status 0.1.0: It sent more than it said.".to_owned(),
            ]
        );
    }

    #[test]
    fn it_says_which_adapters_change_and_which_files_their_hooks_touch() {
        let first = assemble(
            Vec::new(),
            vec![adapter("claude", "0.1.0", &[(".claude/settings.json", "{}")]).entry],
            None,
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap();
        let mut codex = adapter("codex", "0.1.0", &[(".codex/hooks.json", "{}")]).entry;
        codex.tool.display_name = "Codex".to_owned();
        let next = assemble(
            Vec::new(),
            vec![
                adapter(
                    "claude",
                    "0.2.0",
                    &[(".claude/settings.json", "{\"hooks\":{}}")],
                )
                .entry,
                codex,
            ],
            Some(&first),
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap();

        let lines = summary(Some(&first), &next);

        assert_eq!(
            lines[1..],
            [
                "Changes the adapter claude from 0.1.0 to 0.2.0.".to_owned(),
                "  installs other hooks into ~/.claude/settings.json".to_owned(),
                "Adds the adapter codex 0.1.0, for Codex, which runs as the user, outside the sandbox."
                    .to_owned(),
                "  installs hooks into ~/.codex/hooks.json".to_owned(),
            ]
        );
    }

    #[test]
    fn it_says_that_an_adapter_installs_a_module_into_its_agent() {
        let pi = adapter("pi", "0.1.0", &[(".pi/agent/extensions/blossom.ts", "{}")]).entry;
        let first = assemble(Vec::new(), vec![pi], None, Vec::new(), COMMIT.to_owned()).unwrap();

        assert_eq!(
            summary(None, &first)[2],
            "  installs a module into ~/.pi/agent/extensions/blossom.ts"
        );
    }
}
