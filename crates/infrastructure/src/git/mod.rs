use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use blossom_application::worktree::GitFault;

#[cfg(target_os = "macos")]
const PROGRAMS: [&str; 4] = [
    "/opt/homebrew/bin/git",
    "/usr/local/bin/git",
    "/Library/Developer/CommandLineTools/usr/bin/git",
    "/Applications/Xcode.app/Contents/Developer/usr/bin/git",
];
#[cfg(not(target_os = "macos"))]
const PROGRAMS: [&str; 1] = ["/usr/bin/git"];
const ENVIRONMENT: [(&str, &str); 5] = [
    ("PATH", "/usr/bin:/bin"),
    ("LANG", "C"),
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_PAGER", "cat"),
];
const OPTIONS: [&str; 15] = [
    "--no-pager",
    "--no-optional-locks",
    "--literal-pathspecs",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.untrackedCache=false",
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "core.quotePath=false",
    "-c",
    "diff.external=",
    "-c",
    "protocol.allow=never",
];
const LONGEST_OUTPUT: u64 = 64 * 1024;
const LONGEST_SAID: u64 = 4 * 1024;
const MOST_SAID_CHARACTERS: usize = 300;
const POLL: Duration = Duration::from_millis(10);
const ANYONE_RUNS: u32 = 0o111;
const OTHERS_WRITE: u32 = 0o022;
const ROOT: u32 = 0;

pub(crate) struct Git {
    program: PathBuf,
    home: PathBuf,
}

pub(crate) struct Ran {
    pub(crate) is_success: bool,
    pub(crate) code: Option<i32>,
    pub(crate) output: Vec<u8>,
    said: String,
}

impl Ran {
    pub(crate) fn said(&self) -> &str {
        &self.said
    }
}

impl Git {
    pub(crate) fn find(home: &Path) -> Option<Self> {
        Self::among(&PROGRAMS.map(PathBuf::from), home)
    }

    fn among(programs: &[PathBuf], home: &Path) -> Option<Self> {
        programs
            .iter()
            .find(|program| is_a_program(program))
            .map(|program| Self {
                program: program.clone(),
                home: home.to_path_buf(),
            })
    }

    pub(crate) fn run(
        &self,
        folder: &Path,
        arguments: &[&OsStr],
        patience: Duration,
    ) -> Result<Ran, GitFault> {
        let mut command = Command::new(&self.program);
        command
            .args(OPTIONS)
            .args(arguments)
            .current_dir(folder)
            .env_clear()
            .env("HOME", &self.home)
            .env("GIT_CEILING_DIRECTORIES", &self.home)
            .envs(ENVIRONMENT)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        let mut child = command
            .spawn()
            .map_err(|error| GitFault::Failed(said(error.to_string().as_bytes())))?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let output = thread::spawn(move || bounded(stdout, LONGEST_OUTPUT));
        let said_aloud = thread::spawn(move || bounded(stderr, LONGEST_SAID));
        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() < patience => thread::sleep(POLL),
                _ => {
                    if let Ok(group) = libc::pid_t::try_from(child.id()) {
                        unsafe {
                            libc::kill(-group, libc::SIGKILL);
                        }
                    }
                    let _ = child.wait();
                    return Err(GitFault::Slow);
                }
            }
        };
        Ok(Ran {
            is_success: status.success(),
            code: status.code(),
            output: output.join().unwrap_or_default(),
            said: said(&said_aloud.join().unwrap_or_default()),
        })
    }
}

fn bounded(stream: Option<impl Read>, limit: u64) -> Vec<u8> {
    let mut read = Vec::new();
    if let Some(stream) = stream {
        let _ = stream.take(limit).read_to_end(&mut read);
    }
    read
}

fn said(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let visible: String = text
        .chars()
        .map(|character| {
            if character.is_control() || is_hidden(character) {
                ' '
            } else {
                character
            }
        })
        .collect();
    visible
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MOST_SAID_CHARACTERS)
        .collect()
}

fn is_hidden(character: char) -> bool {
    matches!(
        character,
        '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}'
    )
}

fn is_a_program(path: &Path) -> bool {
    let user = unsafe { libc::getuid() };
    fs::canonicalize(path)
        .and_then(fs::metadata)
        .is_ok_and(|metadata| {
            let mode = metadata.permissions().mode();
            metadata.is_file()
                && mode & ANYONE_RUNS != 0
                && mode & OTHERS_WRITE == 0
                && (metadata.uid() == ROOT || metadata.uid() == user)
        })
}

#[cfg(test)]
mod tests;
