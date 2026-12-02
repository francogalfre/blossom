use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::catalog::{CatalogAdapter, CatalogHook};
use blossom_application::package::{PackageFile, PackageIdentifier, PackageTool, PackageVersion};
use blossom_protocol::catalog::{self, CatalogKind, CatalogTool};
use serde_json::{Value, json};

use crate::catalog::digest;

pub(crate) fn listed(built: &Built) -> catalog::CatalogAdapter {
    let adapter = &built.adapter;
    catalog::CatalogAdapter {
        identifier: adapter.identifier.0.clone(),
        version: adapter.version.to_string(),
        kind: CatalogKind::Adapter,
        display_name: adapter.display_name.clone(),
        description: adapter.description.clone(),
        tool: CatalogTool {
            display_name: adapter.tool.display_name.clone(),
            program: adapter.tool.program.clone(),
        },
        size: adapter.size,
        sha256: adapter.digest.clone(),
        hooks: adapter
            .hooks
            .iter()
            .map(|hook| catalog::CatalogHook {
                target: hook.target.display().to_string(),
                sha256: hook.digest.clone(),
            })
            .collect(),
        passed: adapter.has_passed,
    }
}

pub(crate) struct Built {
    pub(crate) files: Vec<PackageFile>,
    pub(crate) adapter: CatalogAdapter,
}

pub(crate) fn built(identifier: &str, version: &str, hooks: &[(&str, &str, &str)]) -> Built {
    let entry = format!("console.log({version:?});");
    let manifest = json!({
        "formatVersion": 1,
        "identifier": identifier,
        "version": version,
        "displayName": "Claude Code",
        "tool": { "displayName": "Claude Code", "program": "claude" },
        "entry": { "path": "main.js", "size": entry.len(), "sha256": digest(entry.as_bytes()) },
        "hooks": hooks.iter().map(|(name, target, content)| json!({
            "path": format!("hooks/{name}.json"),
            "size": content.len(),
            "sha256": digest(content.as_bytes()),
            "target": target,
        })).collect::<Vec<_>>(),
    });
    let manifest = format!("{}\n", serde_json::to_string_pretty(&manifest).unwrap());
    let mut files = vec![
        PackageFile {
            path: "manifest.json".to_owned(),
            content: manifest.clone().into_bytes(),
        },
        PackageFile {
            path: "main.js".to_owned(),
            content: entry.into_bytes(),
        },
    ];
    files.extend(hooks.iter().map(|(name, _, content)| PackageFile {
        path: format!("hooks/{name}.json"),
        content: content.as_bytes().to_vec(),
    }));
    let size = files
        .iter()
        .map(|file| u64::try_from(file.content.len()).unwrap())
        .sum();
    Built {
        adapter: CatalogAdapter {
            identifier: PackageIdentifier(identifier.to_owned()),
            version: PackageVersion::parsed(version).unwrap(),
            display_name: "Claude Code".to_owned(),
            description: "Shows the sessions of Claude Code.".to_owned(),
            tool: PackageTool {
                display_name: "Claude Code".to_owned(),
                program: "claude".to_owned(),
            },
            size,
            digest: digest(manifest.as_bytes()),
            hooks: hooks
                .iter()
                .map(|(_, target, content)| CatalogHook {
                    target: PathBuf::from(target),
                    digest: digest(content.as_bytes()),
                })
                .collect(),
            has_passed: true,
        },
        files,
    }
}

pub(crate) fn placed(folder: &Path, built: &Built) {
    let package = folder.join(&built.adapter.identifier.0);
    for file in &built.files {
        let path = package.join(&file.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &file.content).unwrap();
    }
}

pub(crate) const TEMPLATE: &[u8] = b"{ \"hooks\": {} }\n";

pub(crate) fn write_package(folder: &Path, identifier: &str, version: &str, entry: &[u8]) {
    fs::create_dir_all(folder.join("hooks")).unwrap();
    fs::write(folder.join("main.js"), entry).unwrap();
    fs::write(folder.join("hooks/settings.json"), TEMPLATE).unwrap();
    write_manifest(folder, &manifest(identifier, version, entry));
}

pub(crate) fn write_manifest(folder: &Path, manifest: &Value) {
    fs::write(
        folder.join("manifest.json"),
        serde_json::to_vec_pretty(manifest).unwrap(),
    )
    .unwrap();
}

pub(crate) fn manifest(identifier: &str, version: &str, entry: &[u8]) -> Value {
    json!({
        "formatVersion": 1,
        "identifier": identifier,
        "version": version,
        "displayName": "Claude Code",
        "tool": { "displayName": "Claude Code", "program": "claude" },
        "entry": { "path": "main.js", "size": entry.len(), "sha256": digest(entry) },
        "hooks": [{
            "path": "hooks/settings.json",
            "size": TEMPLATE.len(),
            "sha256": digest(TEMPLATE),
            "target": ".claude/settings.json"
        }]
    })
}
