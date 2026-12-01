use blossom_infrastructure::catalog::digest;
use blossom_protocol::catalog::{CatalogEntry, CatalogKind, Revocation};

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
