use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use blossom_infrastructure::selftest::{self, SelfTestFailure as Failure};

use crate::core::Core;

const CONFIGURATION: &str = "configuration.json";
const MOST_TRIES: u32 = 100;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum SelfTestFailure {
    Folder,
    Core { reason: String },
    Engine,
    Keys,
    Runtime,
    Package { identifier: String },
}

#[uniffi::export]
pub fn self_test(application_path: String) -> Vec<SelfTestFailure> {
    let Some(folder) = folder() else {
        return vec![SelfTestFailure::Folder];
    };
    let failures = failures(Path::new(&application_path), &folder);
    let _ = fs::remove_dir_all(&folder);
    failures
}

fn folder() -> Option<PathBuf> {
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    (0..MOST_TRIES)
        .map(|attempt| {
            std::env::temp_dir().join(format!(
                "blossom-selftest-{}-{started}-{attempt}",
                std::process::id()
            ))
        })
        .find(|folder| fs::create_dir(folder).is_ok())
}

fn failures(application: &Path, folder: &Path) -> Vec<SelfTestFailure> {
    let started = Core::start(
        folder.join(CONFIGURATION).display().to_string(),
        application.display().to_string(),
        folder.display().to_string(),
    );
    let mut failures = match started {
        Ok(core) => {
            core.shut_down();
            Vec::new()
        }
        Err(error) => vec![SelfTestFailure::Core {
            reason: error.to_string(),
        }],
    };
    failures.extend(
        selftest::failures(application, folder)
            .into_iter()
            .map(SelfTestFailure::from),
    );
    failures
}

impl From<Failure> for SelfTestFailure {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Engine => Self::Engine,
            Failure::Keys => Self::Keys,
            Failure::Runtime => Self::Runtime,
            Failure::Package(identifier) => Self::Package { identifier },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_self_test_makes_a_folder_of_its_own() {
        let first = folder().unwrap();
        let second = folder().unwrap();
        assert_ne!(first, second);
        assert!(first.is_dir() && second.is_dir());
        fs::remove_dir_all(first).unwrap();
        fs::remove_dir_all(second).unwrap();
    }

    #[test]
    fn an_application_without_its_runtime_and_packages_still_starts_the_core() {
        let application = std::env::temp_dir().join("blossom-selftest-missing-application");
        let failures = self_test(application.display().to_string());
        assert!(failures.contains(&SelfTestFailure::Runtime));
        assert!(failures.contains(&SelfTestFailure::Package {
            identifier: "claude".to_owned()
        }));
        assert!(
            !failures
                .iter()
                .any(|failure| matches!(failure, SelfTestFailure::Core { .. }))
        );
    }
}
