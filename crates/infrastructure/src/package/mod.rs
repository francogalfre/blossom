use std::path::PathBuf;

use blossom_application::configuration::AdapterCommand;
use blossom_application::connection::IncludedAdapter;
use blossom_application::ports::{AdapterPackage, AdapterPackages};

const RUNNER: &str = "bun";

pub struct ClonePackages {
    root: PathBuf,
}

impl ClonePackages {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl AdapterPackages for ClonePackages {
    fn package(&self, adapter: IncludedAdapter) -> Option<AdapterPackage> {
        let folder = self.root.join(adapter.name());
        let entry = folder.join("source/main.ts");
        if !entry.is_file() {
            return None;
        }
        let hooks = match adapter {
            IncludedAdapter::Claude | IncludedAdapter::Gemini => Some("settings.json"),
            IncludedAdapter::Codex | IncludedAdapter::Cursor => Some("hooks.json"),
            IncludedAdapter::OpenCode | IncludedAdapter::Actions => None,
        };
        Some(AdapterPackage {
            command: AdapterCommand {
                program: RUNNER.to_owned(),
                arguments: vec!["run".to_owned(), entry.to_string_lossy().into_owned()],
            },
            hooks: hooks.map(|file| folder.join(file)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adapter_of_the_clone_runs_with_bun_and_names_its_hooks() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../adapters");
        let packages = ClonePackages::new(root.clone());

        let claude = packages.package(IncludedAdapter::Claude).unwrap();
        assert_eq!(claude.command.program, "bun");
        assert_eq!(
            claude.command.arguments,
            [
                "run".to_owned(),
                root.join("claude/source/main.ts")
                    .to_string_lossy()
                    .into_owned()
            ]
        );
        assert_eq!(claude.hooks, Some(root.join("claude/settings.json")));
        assert_eq!(
            packages.package(IncludedAdapter::OpenCode).unwrap().hooks,
            None
        );
        assert!(
            ClonePackages::new(root.join("none"))
                .package(IncludedAdapter::Codex)
                .is_none()
        );
    }
}
