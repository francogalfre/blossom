use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use blossom_application::connection::RepositoriesFault;

const LONGEST_OUTPUT: u64 = 256 * 1024;
const POLL: Duration = Duration::from_millis(20);
const SIGNED_OUT: i32 = 4;
const PATH_OF_FINDER: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

pub(super) fn repositories(
    program: &Path,
    home: &Path,
    patience: Duration,
) -> Result<Vec<String>, RepositoriesFault> {
    let mut child = Command::new(program)
        .args([
            "repo",
            "list",
            "--limit",
            "200",
            "--json",
            "nameWithOwner",
            "--jq",
            ".[].nameWithOwner",
        ])
        .env_clear()
        .env("HOME", home)
        .env("PATH", PATH_OF_FINDER)
        .env("GH_PROMPT_DISABLED", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| RepositoriesFault::Failed)?;
    let stdout = child.stdout.take().ok_or(RepositoriesFault::Failed)?;
    let reader = thread::spawn(move || {
        let mut output = String::new();
        let _ = stdout.take(LONGEST_OUTPUT).read_to_string(&mut output);
        output
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < patience => thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(RepositoriesFault::Failed);
            }
        }
    };
    match status.code() {
        Some(0) => reader
            .join()
            .map(|output| output.lines().map(str::to_owned).collect())
            .map_err(|_| RepositoriesFault::Failed),
        Some(SIGNED_OUT) => Err(RepositoriesFault::SignedOut),
        _ => Err(RepositoriesFault::Failed),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use super::*;
    use crate::temporary::TemporaryFolder;

    #[test]
    fn the_repositories_gh_lists_are_read_one_per_line() {
        let folder = TemporaryFolder::new("github-listed");
        let gh = double(&folder.0, "printf 'you/app\\nyou/site\\n'\n");

        assert_eq!(
            repositories(&gh, &folder.0, Duration::from_secs(5)),
            Ok(vec!["you/app".to_owned(), "you/site".to_owned()])
        );
    }

    #[test]
    fn a_gh_without_a_session_says_so() {
        let folder = TemporaryFolder::new("github-signed-out");
        let gh = double(&folder.0, "exit 4\n");

        assert_eq!(
            repositories(&gh, &folder.0, Duration::from_secs(5)),
            Err(RepositoriesFault::SignedOut)
        );
    }

    #[test]
    fn a_gh_that_hangs_or_fails_lists_nothing() {
        let folder = TemporaryFolder::new("github-hangs");
        let slow = double(&folder.0, "sleep 30\n");
        let failing = folder.0.join("failing");
        fs::write(&failing, "#!/bin/sh\nexit 1\n").unwrap();
        fs::set_permissions(&failing, fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(
            repositories(&slow, &folder.0, Duration::from_millis(200)),
            Err(RepositoriesFault::Failed)
        );
        assert_eq!(
            repositories(&failing, &folder.0, Duration::from_secs(5)),
            Err(RepositoriesFault::Failed)
        );
    }

    fn double(folder: &Path, body: &str) -> PathBuf {
        let path = folder.join("gh");
        fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }
}
