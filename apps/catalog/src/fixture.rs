use blossom_application::package::PackageFile;
use blossom_infrastructure::catalog::digest;
use blossom_protocol::catalog::{
    CatalogAdapter, CatalogEntry, CatalogHook, CatalogKind, CatalogTool, Revocation,
};
use serde_json::json;

use crate::packaging::Packaged;

pub(crate) fn entry(identifier: &str, version: &str, module: &[u8]) -> CatalogEntry {
    CatalogEntry {
        identifier: identifier.to_owned(),
        version: version.to_owned(),
        kind: CatalogKind::Module,
        display_name: "Status".to_owned(),
        description: "Blossom plugin: whether the services work.".to_owned(),
        logo: None,
        size: u64::try_from(module.len()).unwrap(),
        sha256: digest(module),
        network: vec!["www.githubstatus.com".to_owned()],
        sends: Vec::new(),
        tokens: Vec::new(),
        sends_with_token: Vec::new(),
        files: Vec::new(),
        folders: Vec::new(),
        settings: Vec::new(),
        hidden: Vec::new(),
        indicator: true,
        commands: Vec::new(),
        panel: false,
        passed: true,
        alerts: false,
    }
}

pub(crate) fn revocation(identifier: &str, version: &str, module: &[u8]) -> Revocation {
    Revocation {
        sha256: digest(module),
        identifier: identifier.to_owned(),
        version: version.to_owned(),
        reason: "It sent more than it said.".to_owned(),
    }
}

pub(crate) fn adapter(identifier: &str, version: &str, hooks: &[(&str, &str)]) -> Packaged {
    let entry = format!("console.log({version:?});");
    let manifest = json!({
        "formatVersion": 1,
        "identifier": identifier,
        "version": version,
        "displayName": "Claude Code",
        "tool": { "displayName": "Claude Code", "program": "claude" },
        "entry": { "path": "main.js", "size": entry.len(), "sha256": digest(entry.as_bytes()) },
        "hooks": hooks.iter().map(|(target, content)| json!({
            "path": "hooks/settings.json",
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
    files.extend(hooks.iter().map(|(_, content)| PackageFile {
        path: "hooks/settings.json".to_owned(),
        content: content.as_bytes().to_vec(),
    }));
    Packaged {
        entry: CatalogAdapter {
            identifier: identifier.to_owned(),
            version: version.to_owned(),
            kind: CatalogKind::Adapter,
            display_name: "Claude Code".to_owned(),
            description: "Shows the sessions of Claude Code.".to_owned(),
            tool: CatalogTool {
                display_name: "Claude Code".to_owned(),
                program: "claude".to_owned(),
            },
            size: files
                .iter()
                .map(|file| u64::try_from(file.content.len()).unwrap())
                .sum(),
            sha256: digest(manifest.as_bytes()),
            hooks: hooks
                .iter()
                .map(|(target, content)| CatalogHook {
                    target: (*target).to_owned(),
                    sha256: digest(content.as_bytes()),
                })
                .collect(),
            passed: true,
        },
        files,
    }
}
