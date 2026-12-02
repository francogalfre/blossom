use std::fs;
use std::path::Path;

use blossom_infrastructure::selftest::{self, SelfTestFailure as Failure};

use crate::core::Core;

const CONFIGURATION: &str = "configuration.json";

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
    let folder = std::env::temp_dir().join(format!("blossom-selftest-{}", std::process::id()));
    if fs::create_dir(&folder).is_err() {
        return vec![SelfTestFailure::Folder];
    }
    let failures = failures(Path::new(&application_path), &folder);
    let _ = fs::remove_dir_all(&folder);
    failures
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
