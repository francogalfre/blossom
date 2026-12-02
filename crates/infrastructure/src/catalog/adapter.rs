use std::path::{Component, Path, PathBuf};

use blossom_application::catalog::{CatalogAdapter, CatalogHook};
use blossom_application::package::{PackageIdentifier, PackageTool, PackageVersion};
use blossom_protocol::catalog::{self, MAXIMUM_HOOK_COUNT, MAXIMUM_PACKAGE_SIZE};
use blossom_protocol::plugin::MAXIMUM_TEXT_LENGTH;

use super::digest::DIGEST_LENGTH;
use super::hexadecimal::is_hexadecimal;
use super::translation::{identifier, line, version};
use crate::plugin::text::{flattened, is_plain_line};

pub(super) fn translated(adapter: catalog::CatalogAdapter) -> Result<CatalogAdapter, String> {
    let name = identifier(adapter.identifier)?;
    let version = version(adapter.version)?;
    if adapter.kind != catalog::CatalogKind::Adapter {
        return Err(format!("`{name}` is a plugin, listed among the adapters"));
    }
    if !is_hexadecimal(&adapter.sha256, DIGEST_LENGTH) {
        return Err(format!(
            "the sha256 of the adapter `{name}` is not 64 lowercase hexadecimal digits"
        ));
    }
    if adapter.size == 0 || adapter.size > MAXIMUM_PACKAGE_SIZE {
        return Err(format!(
            "the size of the adapter `{name}` is not between 1 and {MAXIMUM_PACKAGE_SIZE} bytes"
        ));
    }
    if adapter.hooks.len() > MAXIMUM_HOOK_COUNT {
        return Err(format!(
            "the adapter `{name}` brings more than {MAXIMUM_HOOK_COUNT} hooks"
        ));
    }
    let mut hooks: Vec<CatalogHook> = Vec::new();
    for hook in adapter.hooks {
        let is_new = !hooks
            .iter()
            .any(|known| known.target.as_os_str() == hook.target.as_str());
        if !is_target(&hook.target) || !is_hexadecimal(&hook.sha256, DIGEST_LENGTH) || !is_new {
            return Err(format!(
                "the adapter `{name}` names hooks for `{}` that it may not",
                flattened(&hook.target, MAXIMUM_TEXT_LENGTH)
            ));
        }
        hooks.push(CatalogHook {
            target: PathBuf::from(hook.target),
            digest: hook.sha256,
        });
    }
    if !is_program(&adapter.tool.program) {
        return Err(format!(
            "the adapter `{name}` names a program `{}` that is not one plain word",
            flattened(&adapter.tool.program, MAXIMUM_TEXT_LENGTH)
        ));
    }
    Ok(CatalogAdapter {
        display_name: line(adapter.display_name, &name, "name")?,
        description: line(adapter.description, &name, "description")?,
        tool: PackageTool {
            display_name: line(adapter.tool.display_name, &name, "tool")?,
            program: adapter.tool.program,
        },
        version: PackageVersion::parsed(&version).ok_or_else(|| {
            format!("the version of the adapter `{name}` is not three whole numbers")
        })?,
        identifier: PackageIdentifier(name),
        size: adapter.size,
        digest: adapter.sha256,
        hooks,
        has_passed: adapter.passed,
    })
}

pub(crate) fn is_target(text: &str) -> bool {
    let path = Path::new(text);
    is_plain_line(text, MAXIMUM_TEXT_LENGTH)
        && !text.ends_with('/')
        && !text.starts_with('~')
        && path.components().count() > 0
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        && text.split('/').all(|part| !part.is_empty() && part != ".")
}

pub(crate) fn is_program(text: &str) -> bool {
    is_plain_line(text, MAXIMUM_TEXT_LENGTH)
        && !text.starts_with('-')
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "._-".contains(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_a_path_under_the_home_folder_that_cannot_leave_it() {
        for text in [".claude/settings.json", ".codex/hooks.json", "a/b/c.json"] {
            assert!(is_target(text), "{text:?}");
        }
        for text in [
            "",
            "/etc/passwd",
            "../.ssh/authorized_keys",
            ".claude/../../x",
            "~/.claude/settings.json",
            ".claude//settings.json",
            "./.claude/settings.json",
            ".claude/",
            ".claude/settings.json\n",
            ".claude/\u{202e}nosj.sgnittes",
        ] {
            assert!(!is_target(text), "{text:?}");
        }
    }

    #[test]
    fn a_program_is_one_plain_word() {
        for text in ["claude", "codex", "cursor-agent", "gemini"] {
            assert!(is_program(text), "{text:?}");
        }
        for text in [
            "",
            "/usr/bin/claude",
            "claude code",
            "-e",
            "claude;rm",
            "cl\u{e1}ude",
        ] {
            assert!(!is_program(text), "{text:?}");
        }
    }
}
