use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const MARK: &str = "blossom-path-0b5f";
const LONGEST_OUTPUT: u64 = 64 * 1024;
const POLL: Duration = Duration::from_millis(20);
const PATH_OF_FINDER: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

pub(super) fn login_path(shell: &Path, home: &Path, patience: Duration) -> Vec<PathBuf> {
    let Ok(mut child) = Command::new(shell)
        .args([
            "-l",
            "-c",
            &format!("printf '\\n{MARK}%s{MARK}\\n' \"$PATH\""),
        ])
        .env_clear()
        .env("HOME", home)
        .env("PATH", PATH_OF_FINDER)
        .env("SHELL", shell)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
    else {
        return Vec::new();
    };
    let Some(stdout) = child.stdout.take() else {
        return Vec::new();
    };
    let reader = thread::spawn(move || {
        let mut output = String::new();
        let _ = stdout.take(LONGEST_OUTPUT).read_to_string(&mut output);
        output
    });
    let started = Instant::now();
    let has_ended = loop {
        match child.try_wait() {
            Ok(Some(_)) => break true,
            Ok(None) if started.elapsed() < patience => thread::sleep(POLL),
            _ => break false,
        }
    };
    if !has_ended {
        if let Ok(group) = libc::pid_t::try_from(child.id()) {
            unsafe {
                libc::kill(-group, libc::SIGKILL);
            }
        }
        let _ = child.wait();
        return Vec::new();
    }
    reader
        .join()
        .map(|output| folders(&output))
        .unwrap_or_default()
}

fn folders(output: &str) -> Vec<PathBuf> {
    let Some(path) = output
        .split(MARK)
        .nth(1)
        .filter(|_| output.matches(MARK).count() == 2)
    else {
        return Vec::new();
    };
    path.split(':')
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::temporary::TemporaryFolder;

    const SYSTEM_SHELL: &str = "/bin/sh";

    #[test]
    fn the_path_of_a_login_shell_is_read_between_the_marks_whatever_it_prints() {
        let home = TemporaryFolder::new("shell-path");
        profile(
            &home.0,
            "echo 'welcome back'\nPATH=/opt/tools/bin:relative:/usr/bin\n",
        );

        let found = login_path(Path::new(SYSTEM_SHELL), &home.0, Duration::from_secs(5));

        assert_eq!(
            found,
            [PathBuf::from("/opt/tools/bin"), PathBuf::from("/usr/bin")]
        );
    }

    #[test]
    fn a_shell_that_hangs_is_stopped_and_gives_nothing() {
        let home = TemporaryFolder::new("shell-hangs");
        profile(&home.0, "sleep 30\n");

        let started = Instant::now();
        let found = login_path(Path::new(SYSTEM_SHELL), &home.0, Duration::from_millis(300));

        assert!(found.is_empty());
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_shell_that_cannot_start_gives_nothing() {
        let home = TemporaryFolder::new("shell-missing");

        assert!(login_path(&home.0.join("none"), &home.0, Duration::from_secs(1)).is_empty());
    }

    fn profile(home: &Path, body: &str) {
        fs::write(home.join(".profile"), body).unwrap();
    }
}
