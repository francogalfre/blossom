use std::path::PathBuf;

use blossom_application::configuration::AdapterCommand;
use blossom_application::connection::IncludedAdapter;
use blossom_application::package::{
    HookTemplate, PackageIdentifier, PackageOrigin, PackageTool, PackageVersion, ResolvedPackage,
};
use blossom_application::ports::AdapterPackages;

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
    fn resolve(&self, identifier: &PackageIdentifier) -> Option<ResolvedPackage> {
        let adapter = IncludedAdapter::named(&identifier.0)?;
        let folder = self.root.join(adapter.name());
        let entry = folder.join("source/main.ts");
        if !entry.is_file() {
            return None;
        }
        let (program, hooks): (&str, &[(&str, &str)]) = match adapter {
            IncludedAdapter::Claude => ("claude", &[("settings.json", ".claude/settings.json")]),
            IncludedAdapter::Codex => ("codex", &[("hooks.json", ".codex/hooks.json")]),
            IncludedAdapter::Gemini => ("gemini", &[("settings.json", ".gemini/settings.json")]),
            IncludedAdapter::Cursor => ("cursor-agent", &[("hooks.json", ".cursor/hooks.json")]),
            IncludedAdapter::OpenCode => ("opencode", &[]),
            IncludedAdapter::Actions => ("gh", &[]),
        };
        Some(ResolvedPackage {
            identifier: identifier.clone(),
            version: version(),
            origin: PackageOrigin::Included,
            display_name: adapter.display_name().to_owned(),
            tool: PackageTool {
                display_name: adapter.display_name().to_owned(),
                program: program.to_owned(),
            },
            command: AdapterCommand {
                program: RUNNER.to_owned(),
                arguments: vec!["run".to_owned(), entry.to_string_lossy().into_owned()],
            },
            hooks: hooks
                .iter()
                .map(|(template, target)| HookTemplate {
                    path: folder.join(template),
                    target: PathBuf::from(target),
                })
                .collect(),
        })
    }
}

fn version() -> PackageVersion {
    let mut parts = env!("CARGO_PKG_VERSION")
        .split('.')
        .map(|part| part.parse().unwrap_or(0));
    PackageVersion {
        major: parts.next().unwrap_or(0),
        minor: parts.next().unwrap_or(0),
        patch: parts.next().unwrap_or(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adapter_of_the_clone_runs_with_bun_and_names_its_hooks() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../adapters");
        let packages = ClonePackages::new(root.clone());
        let identifier = |name: &str| PackageIdentifier(name.to_owned());

        let claude = packages.resolve(&identifier("claude")).unwrap();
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
        assert_eq!(
            claude.hooks,
            [HookTemplate {
                path: root.join("claude/settings.json"),
                target: PathBuf::from(".claude/settings.json"),
            }]
        );
        assert_eq!(claude.tool.program, "claude");
        assert!(
            packages
                .resolve(&identifier("opencode"))
                .unwrap()
                .hooks
                .is_empty()
        );
        assert!(packages.resolve(&identifier("mock")).is_none());
        assert!(
            ClonePackages::new(root.join("none"))
                .resolve(&identifier("codex"))
                .is_none()
        );
    }
}
