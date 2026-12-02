use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::catalog::digest;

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
