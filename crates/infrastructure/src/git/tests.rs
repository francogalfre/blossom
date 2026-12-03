use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use super::*;
use crate::temporary::TemporaryFolder;

const PATIENCE: Duration = Duration::from_secs(5);

#[test]
fn git_is_taken_only_from_the_fixed_folders_as_a_regular_program() {
    let folder = TemporaryFolder::new("git-programs");
    let missing = folder.0.join("missing");
    let directory = folder.0.join("directory");
    fs::create_dir_all(&directory).unwrap();
    let plain = folder.0.join("plain");
    fs::write(&plain, "").unwrap();
    let shared = fake(&folder.0, "shared", "exit 0\n");
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();
    let program = fake(&folder.0, "program", "exit 0\n");

    let found = Git::among(
        &[missing, directory, plain, shared, program.clone()],
        &folder.0,
    )
    .unwrap();

    assert_eq!(found.program, program);
    assert!(PROGRAMS.iter().all(|path| path.ends_with("/git")));
    assert!(!PROGRAMS.contains(&"/usr/bin/git"));
}

#[test]
fn git_runs_with_an_environment_built_from_nothing_and_the_options_before_the_order() {
    let folder = TemporaryFolder::new("git-environment");
    let program = fake(
        &folder.0,
        "git",
        "env | sort\nprintf 'argument %s\\n' \"$@\"\npwd\n",
    );
    let git = Git::among(&[program], &folder.0).unwrap();

    let ran = git
        .run(
            &folder.0,
            &[OsStr::new("status"), OsStr::new("$(touch x)")],
            PATIENCE,
        )
        .unwrap();
    let text = String::from_utf8(ran.output).unwrap();
    let variables: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with("argument ") && !line.starts_with('/'))
        .filter(|line| {
            !line.starts_with("PWD=") && !line.starts_with("SHLVL=") && !line.starts_with("_=")
        })
        .collect();
    let arguments: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("argument "))
        .collect();

    let mut expected: Vec<String> = ENVIRONMENT
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .chain([
            format!("HOME={}", folder.0.display()),
            format!("GIT_CEILING_DIRECTORIES={}", folder.0.display()),
        ])
        .collect();
    expected.sort();
    assert_eq!(variables, expected);
    assert_eq!(&arguments[..OPTIONS.len()], OPTIONS);
    assert_eq!(&arguments[OPTIONS.len()..], ["status", "$(touch x)"]);
    assert!(!folder.0.join("x").exists());
}

#[test]
fn a_git_that_runs_too_long_is_stopped_and_its_output_is_bounded() {
    let folder = TemporaryFolder::new("git-bounds");
    let slow = Git::among(&[fake(&folder.0, "slow", "sleep 30\n")], &folder.0).unwrap();
    let loud = Git::among(
        &[fake(
            &folder.0,
            "loud",
            "head -c 1000000 /dev/zero | tr '\\0' a\n",
        )],
        &folder.0,
    )
    .unwrap();

    let started = Instant::now();
    assert!(matches!(
        slow.run(&folder.0, &[], Duration::from_millis(300)),
        Err(GitFault::Slow)
    ));
    assert!(started.elapsed() < Duration::from_secs(5));
    let ran = loud.run(&folder.0, &[], PATIENCE).unwrap();
    assert_eq!(ran.output.len(), usize::try_from(LONGEST_OUTPUT).unwrap());
}

#[test]
fn what_git_says_when_it_fails_is_kept_short_and_without_control_characters() {
    let folder = TemporaryFolder::new("git-said");
    let program = fake(
        &folder.0,
        "git",
        "printf 'fatal: \\033[31mbad\\033[0m\\r\\n\\342\\200\\256reversed\\n' >&2\nhead -c 5000 /dev/zero | tr '\\0' b >&2\nexit 128\n",
    );
    let git = Git::among(&[program], &folder.0).unwrap();

    let ran = git.run(&folder.0, &[], PATIENCE).unwrap();
    let said = ran.said();
    assert!(!ran.is_success);
    assert_eq!(ran.code, Some(128));

    assert!(said.starts_with("fatal: [31mbad [0m reversed b"), "{said}");
    assert!(
        !said
            .chars()
            .any(|character| character.is_control() || is_hidden(character))
    );
    assert_eq!(said.chars().count(), MOST_SAID_CHARACTERS);
}

#[test]
fn the_rules_are_those_of_the_sdk_but_for_the_configuration_writing_reads() {
    let rules: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../sdks/adapter/source/git/rules.json"
    ))
    .unwrap();
    let texts = |key: &str| -> Vec<String> {
        rules[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|text| text.as_str().unwrap().to_owned())
            .collect()
    };
    let mut environment: Vec<(String, String)> = rules["environment"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(name, _)| !READ_ONLY_ENVIRONMENT.contains(&name.as_str()))
        .map(|(name, value)| (name.clone(), value.as_str().unwrap().to_owned()))
        .collect();
    let mut ours: Vec<(String, String)> = ENVIRONMENT
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    environment.sort_unstable();
    ours.sort_unstable();

    assert_eq!(texts("programs"), PROGRAMS);
    assert_eq!(texts("options"), OPTIONS);
    assert_eq!(environment, ours);
    assert_eq!(
        rules["environment"].as_object().unwrap().len(),
        ENVIRONMENT.len() + READ_ONLY_ENVIRONMENT.len()
    );
}

const READ_ONLY_ENVIRONMENT: [&str; 3] = [
    "GIT_CONFIG_NOSYSTEM",
    "GIT_CONFIG_GLOBAL",
    "GIT_ATTR_NOSYSTEM",
];

fn fake(folder: &Path, name: &str, body: &str) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}
