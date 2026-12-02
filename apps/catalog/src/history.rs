use std::path::Path;
use std::process::Command;

const README: &str = "README.md";

pub(crate) fn clean_commit(repository: &Path) -> Result<String, String> {
    let changes = git(repository, &["status", "--porcelain"])?;
    if !changes.is_empty() {
        return Err(
            "the checkout has changes that are not committed: the catalog is built only from a commit"
                .to_owned(),
        );
    }
    head(repository)
}

pub(crate) fn head(repository: &Path) -> Result<String, String> {
    git(repository, &["rev-parse", "HEAD"])
}

pub(crate) fn present(repository: &Path, commit: &str) -> Result<(), String> {
    if git(
        repository,
        &["cat-file", "-e", &format!("{commit}^{{commit}}")],
    )
    .is_ok()
    {
        return Ok(());
    }
    let mut arguments = vec!["fetch", "--quiet", "--no-tags"];
    if git(repository, &["rev-parse", "--is-shallow-repository"])? == "true" {
        arguments.push("--depth=1");
    }
    arguments.extend(["origin", commit]);
    git(repository, &arguments).map(|_| ()).map_err(|_| {
        format!(
            "the commit {commit}, which the catalog published was built from, is not in this checkout and could not be fetched from origin"
        )
    })
}

pub(crate) fn unbumped(
    repository: &Path,
    commit: &str,
    folder: &str,
    version: &str,
    manifest: &str,
) -> Option<String> {
    match changed_since(repository, commit, folder) {
        Ok(changed) if changed.is_empty() => None,
        Ok(changed) => Some(format!(
            "{folder} changed since {version} was published from commit {commit}, and its version is still {version}: raise the version in {folder}/{manifest}, or the change is never published. Changed:\n  {}",
            changed.join("\n  ")
        )),
        Err(problem) => Some(format!("{folder}: {problem}")),
    }
}

fn changed_since(repository: &Path, commit: &str, folder: &str) -> Result<Vec<String>, String> {
    let readme = format!(":(exclude){folder}/{README}");
    let changed = git(
        repository,
        &["diff", "--name-only", commit, "--", folder, &readme],
    )?;
    Ok(changed.lines().map(str::to_owned).collect())
}

fn git(repository: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(repository)
        .output()
        .map_err(|error| format!("git could not be started: {error}"))?;
    if !output.status.success() {
        return Err(format!("git {} failed", arguments.join(" ")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use blossom_harness::TemporaryFolder;

    use super::*;

    fn committed(repository: &Path, message: &str) -> String {
        for arguments in [
            vec!["add", "--all"],
            vec![
                "-c",
                "user.name=catalog",
                "-c",
                "user.email=catalog@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "--message",
                message,
            ],
        ] {
            git(repository, &arguments).unwrap();
        }
        head(repository).unwrap()
    }

    #[test]
    fn only_what_changed_in_the_folder_since_the_commit_is_named_and_never_its_readme() {
        let repository = TemporaryFolder::new("catalog-history");
        let root = repository.path();
        git(root, &["init", "--quiet"]).unwrap();
        let folder = root.join("plugins/status");
        fs::create_dir_all(folder.join("src")).unwrap();
        fs::create_dir_all(root.join("sdks/plugin")).unwrap();
        fs::write(folder.join("src/lib.rs"), "fn first() {}\n").unwrap();
        fs::write(folder.join(README), "# Status\n").unwrap();
        fs::write(root.join("sdks/plugin/lib.rs"), "fn shared() {}\n").unwrap();
        let published = committed(root, "first");

        fs::write(folder.join(README), "# Status, the services\n").unwrap();
        fs::write(root.join("sdks/plugin/lib.rs"), "fn changed() {}\n").unwrap();
        committed(root, "shared");
        assert_eq!(
            changed_since(root, &published, "plugins/status"),
            Ok(Vec::new())
        );

        fs::write(folder.join("src/lib.rs"), "fn second() {}\n").unwrap();
        assert_eq!(
            changed_since(root, &published, "plugins/status"),
            Ok(vec!["plugins/status/src/lib.rs".to_owned()])
        );
    }

    #[test]
    fn a_folder_changed_without_a_new_version_says_which_version_to_raise() {
        let repository = TemporaryFolder::new("catalog-unbumped");
        let root = repository.path();
        git(root, &["init", "--quiet"]).unwrap();
        let folder = root.join("adapters/claude");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("main.ts"), "first\n").unwrap();
        let published = committed(root, "first");
        assert_eq!(
            unbumped(root, &published, "adapters/claude", "0.2.0", "package.json"),
            None
        );

        fs::write(folder.join("main.ts"), "second\n").unwrap();
        committed(root, "second");

        let problem =
            unbumped(root, &published, "adapters/claude", "0.2.0", "package.json").unwrap();
        assert!(
            problem.starts_with(&format!(
                "adapters/claude changed since 0.2.0 was published from commit {published}, and its version is still 0.2.0: raise the version in adapters/claude/package.json"
            )),
            "{problem}"
        );
        assert!(
            problem.ends_with("\n  adapters/claude/main.ts"),
            "{problem}"
        );
    }

    #[test]
    fn a_commit_that_cannot_be_found_compares_nothing() {
        let repository = TemporaryFolder::new("catalog-history-missing");
        git(repository.path(), &["init", "--quiet"]).unwrap();

        let problem = present(
            repository.path(),
            "0123456789abcdef0123456789abcdef01234567",
        )
        .unwrap_err();

        assert!(problem.contains("could not be fetched"), "{problem}");
    }
}
