use blossom_application::catalog::CatalogFailure;
use blossom_application::plugin::PluginKind;
use blossom_protocol::catalog::{
    CATALOG_VERSION, CatalogCommand, CatalogEntry, CatalogIndex, CatalogKind, Revocation,
};
use blossom_protocol::logo::Logo;
use blossom_protocol::plugin::{CredentialKind, CredentialPermission};

use super::fixture::Signer;
use super::{digest, is_version, read};
use crate::package::fixture::{built, listed};

const SETTINGS: (&str, &str, &str) = ("settings", ".claude/settings.json", "{\"hooks\":{}}");

fn entry(identifier: &str) -> CatalogEntry {
    CatalogEntry {
        identifier: identifier.to_owned(),
        version: "0.1.0".to_owned(),
        kind: CatalogKind::Module,
        display_name: "Status".to_owned(),
        description: "Blossom plugin: whether the services work.".to_owned(),
        logo: Some(Logo::Catalog("github".to_owned())),
        size: 1024,
        sha256: digest(identifier.as_bytes()),
        network: vec!["www.githubstatus.com".to_owned()],
        sends: Vec::new(),
        tokens: vec![CredentialPermission {
            host: "www.githubstatus.com".to_owned(),
            kind: CredentialKind::Bearer,
        }],
        sends_with_token: Vec::new(),
        files: vec!["~/.config/blossom/status.json".to_owned()],
        folders: vec!["repository".to_owned()],
        settings: vec!["repositories".to_owned()],
        hidden: vec![".git/HEAD".to_owned()],
        alerts: None,
        indicator: true,
        commands: vec![CatalogCommand {
            identifier: "refresh".to_owned(),
            title: "Refresh".to_owned(),
        }],
        panel: true,
        passed: true,
    }
}

fn index() -> CatalogIndex {
    CatalogIndex {
        catalog_version: CATALOG_VERSION,
        sequence: 3,
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        plugins: vec![entry("status"), entry("news")],
        adapters: vec![listed(&built("claude", "0.2.0", &[SETTINGS]))],
        revoked: vec![Revocation {
            sha256: digest(b"withdrawn"),
            identifier: "status".to_owned(),
            version: "0.0.9".to_owned(),
            reason: "It sent more than it said.".to_owned(),
        }],
    }
}

fn signed(
    signer: &Signer,
    bytes: &[u8],
) -> Result<blossom_application::catalog::Catalog, CatalogFailure> {
    read(bytes, signer.sign(bytes).as_bytes(), &[&signer.key()])
}

fn refused(change: impl FnOnce(&mut CatalogIndex)) -> CatalogFailure {
    let signer = Signer::new();
    let mut index = index();
    change(&mut index);
    let bytes = serde_json::to_vec(&index).unwrap();
    signed(&signer, &bytes).expect_err("a hostile index was read")
}

#[test]
fn a_signed_index_is_read_with_every_entry_and_revocation() {
    let signer = Signer::new();
    let bytes = serde_json::to_vec_pretty(&index()).unwrap();

    let catalog = signed(&signer, &bytes).unwrap();

    assert_eq!(catalog.sequence, 3);
    assert_eq!(catalog.entries.len(), 2);
    let status = &catalog.entries[0];
    assert_eq!(status.identifier.0, "status");
    assert_eq!(status.digest, digest(b"status"));
    assert!(status.asks.hosts.contains("www.githubstatus.com"));
    assert!(status.asks.paths.contains("~/.config/blossom/status.json"));
    assert_eq!(status.credentials[0].host, "www.githubstatus.com");
    assert_eq!(status.contributions.commands[0].title, "Refresh");
    assert!(status.has_passed && status.logo.is_some());
    assert_eq!(catalog.revoked[0].digest, digest(b"withdrawn"));
}

#[test]
fn a_key_an_index_does_not_come_from_reads_nothing_of_it() {
    let signer = Signer::new();
    let stranger = Signer::new();
    let bytes = b"{ not even json";

    assert_eq!(
        read(bytes, stranger.sign(bytes).as_bytes(), &[&signer.key()]),
        Err(CatalogFailure::Unsigned)
    );
}

#[test]
fn an_index_changed_after_it_was_signed_is_refused() {
    let signer = Signer::new();
    let bytes = serde_json::to_vec(&index()).unwrap();
    let signature = signer.sign(&bytes);
    let mut changed = index();
    changed.plugins[0].sha256 = digest(b"another module");
    let changed = serde_json::to_vec(&changed).unwrap();

    assert_eq!(
        read(&changed, signature.as_bytes(), &[&signer.key()]),
        Err(CatalogFailure::Unsigned)
    );
}

#[test]
fn an_index_past_one_mebibyte_is_refused_before_its_signature_is_checked() {
    let signer = Signer::new();
    let bytes = vec![b' '; 1024 * 1024 + 1];

    assert_eq!(
        read(&bytes, signer.sign(&bytes).as_bytes(), &[&signer.key()]),
        Err(CatalogFailure::TooLarge)
    );
}

#[test]
fn a_signed_index_that_is_not_one_is_malformed() {
    let signer = Signer::new();
    let deep = format!("{}{}", "[".repeat(10_000), "]".repeat(10_000));

    for bytes in [
        &b""[..],
        b"null",
        b"{ \"catalogVersion\": 1",
        b"{ \"catalogVersion\": 2, \"plugins\": [] }",
        b"{ \"catalogVersion\": 1 }",
        b"\xff\xfe",
        deep.as_bytes(),
    ] {
        assert!(
            matches!(signed(&signer, bytes), Err(CatalogFailure::Malformed(_))),
            "{:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
fn a_name_that_would_end_up_in_a_path_or_an_address_is_refused() {
    for name in [
        "../configuration",
        "status/../../etc",
        "%2e%2e",
        "status?x=1",
        "status#top",
        "Status",
        "st\u{e1}tus",
        "status\u{0}",
        "",
        "-status",
        &"a".repeat(65),
    ] {
        let failure = refused(|index| index.plugins[0].identifier = name.to_owned());
        assert!(matches!(failure, CatalogFailure::Malformed(_)), "{name:?}");
        let failure = refused(|index| index.revoked[0].identifier = name.to_owned());
        assert!(matches!(failure, CatalogFailure::Malformed(_)), "{name:?}");
    }
}

#[test]
fn a_version_that_is_not_three_whole_numbers_is_refused() {
    for version in [
        "1.0",
        "1.0.0.0",
        "01.0.0",
        "1.0.0-beta",
        "1.0.0/../../index",
        "1..0",
        " 1.0.0",
        "\u{0661}.0.0",
        &format!("{}.0.0", "9".repeat(40)),
    ] {
        assert!(!is_version(version), "{version:?}");
        let failure = refused(|index| index.plugins[0].version = version.to_owned());
        assert!(
            matches!(failure, CatalogFailure::Malformed(_)),
            "{version:?}"
        );
    }
    for version in ["0.1.0", "1.20.300", "0.0.0"] {
        assert!(is_version(version), "{version:?}");
    }
}

#[test]
fn what_an_entry_asks_for_is_written_the_way_a_manifest_writes_it() {
    let changes: [fn(&mut CatalogIndex); 14] = [
        |index| index.plugins[0].tokens[0].host = "elsewhere.example.com".to_owned(),
        |index| index.plugins[0].sends_with_token = vec!["www.githubstatus.com".to_owned()],
        |index| index.plugins[0].network = vec!["https://www.githubstatus.com".to_owned()],
        |index| index.plugins[0].network = vec!["*.github.com".to_owned()],
        |index| index.plugins[0].sends = vec!["api.github.com".to_owned()],
        |index| index.plugins[0].files = vec!["/etc/passwd".to_owned()],
        |index| index.plugins[0].files = vec!["~/../secret".to_owned()],
        |index| index.plugins[0].folders = vec!["../home".to_owned()],
        |index| index.plugins[0].settings = vec!["Key".to_owned()],
        |index| index.plugins[0].hidden = vec!["a\nb".to_owned()],
        |index| index.plugins[0].display_name = "Status\u{202e}".to_owned(),
        |index| index.plugins[0].description = "x".repeat(129),
        |index| index.plugins[0].commands[0].identifier = "Refresh All".to_owned(),
        |index| index.plugins[0].network = vec!["a.example".to_owned(); 33],
    ];
    for change in changes {
        assert!(matches!(refused(change), CatalogFailure::Malformed(_)));
    }
}

#[test]
fn a_key_an_entry_carries_that_this_blossom_does_not_know_is_read_past() {
    let signer = Signer::new();
    let mut written = serde_json::to_value(index()).unwrap();
    written["plugins"][0]["askedTomorrow"] = serde_json::json!(["a.example.com"]);
    written["adapters"][0]["askedTomorrow"] = serde_json::json!(true);
    written["askedTomorrow"] = serde_json::json!(1);

    let catalog = signed(&signer, &serde_json::to_vec(&written).unwrap()).unwrap();

    assert_eq!(catalog.entries.len(), 2);
    assert_eq!(catalog.adapters.len(), 1);
}

#[test]
fn an_entry_says_whether_it_asks_for_alerts_and_one_published_before_says_nothing() {
    let signer = Signer::new();
    let mut index = index();
    index.plugins[0].alerts = Some(true);
    index.plugins[1].alerts = Some(false);
    let written = serde_json::to_vec(&index).unwrap();
    let catalog = signed(&signer, &written).unwrap();

    assert_eq!(catalog.entries[0].asks_for_alerts, Some(true));
    assert_eq!(catalog.entries[1].asks_for_alerts, Some(false));

    let mut published = serde_json::to_value(&index).unwrap();
    for entry in published["plugins"].as_array_mut().unwrap() {
        entry.as_object_mut().unwrap().remove("alerts");
    }
    let catalog = signed(&signer, &serde_json::to_vec(&published).unwrap()).unwrap();
    assert_eq!(catalog.entries[0].asks_for_alerts, None);

    index.plugins[0].alerts = None;
    let written = String::from_utf8(serde_json::to_vec(&index).unwrap()).unwrap();
    assert_eq!(written.matches("\"alerts\"").count(), 1);
}

#[test]
fn an_entry_must_carry_a_digest_and_a_size_a_module_can_have() {
    let changes: [fn(&mut CatalogIndex); 6] = [
        |index| index.plugins[0].sha256 = index.plugins[0].sha256.to_uppercase(),
        |index| index.plugins[0].sha256 = "00".to_owned(),
        |index| index.plugins[0].size = 0,
        |index| index.plugins[0].size = 32 * 1024 * 1024 + 1,
        |index| index.revoked[0].sha256 = "revoked".to_owned(),
        |index| index.commit = "main".to_owned(),
    ];
    for change in changes {
        assert!(matches!(refused(change), CatalogFailure::Malformed(_)));
    }
}

#[test]
fn a_script_is_listed_with_its_kind_and_no_larger_than_a_script_can_be() {
    let signer = Signer::new();
    let mut index = index();
    index.plugins[1].kind = CatalogKind::Script;
    index.plugins[1].size = 4 * 1024 * 1024;
    let catalog = signed(&signer, &serde_json::to_vec(&index).unwrap()).unwrap();

    assert_eq!(catalog.entries[0].kind, PluginKind::Module);
    assert_eq!(catalog.entries[1].kind, PluginKind::Script);
    assert!(matches!(
        refused(|index| {
            index.plugins[1].kind = CatalogKind::Script;
            index.plugins[1].size = 4 * 1024 * 1024 + 1;
        }),
        CatalogFailure::Malformed(_)
    ));
    for older in [1, 2] {
        let written = serde_json::to_vec(&index).unwrap();
        let written = String::from_utf8(written).unwrap().replace(
            "\"catalogVersion\":3",
            &format!("\"catalogVersion\":{older}"),
        );
        assert!(matches!(
            signed(&signer, written.as_bytes()),
            Err(CatalogFailure::Malformed(detail)) if detail.contains(&format!("version {older}"))
        ));
    }
}

#[test]
fn a_signed_index_lists_its_adapters_with_the_tool_and_the_files_their_hooks_touch() {
    let signer = Signer::new();
    let catalog = signed(&signer, &serde_json::to_vec(&index()).unwrap()).unwrap();

    let claude = &catalog.adapters[0];
    assert_eq!(claude.identifier.0, "claude");
    assert_eq!(claude.version.to_string(), "0.2.0");
    assert_eq!(claude.tool.program, "claude");
    assert_eq!(
        claude.hooks[0].target,
        std::path::PathBuf::from(".claude/settings.json")
    );
    assert_eq!(claude.hooks[0].digest, digest(SETTINGS.2.as_bytes()));
}

#[test]
fn an_adapter_listed_as_a_plugin_or_a_plugin_listed_as_an_adapter_is_refused() {
    let changes: [fn(&mut CatalogIndex); 3] = [
        |index| index.plugins[0].kind = CatalogKind::Adapter,
        |index| index.adapters[0].kind = CatalogKind::Module,
        |index| index.adapters[0].kind = CatalogKind::Script,
    ];
    for change in changes {
        assert!(matches!(refused(change), CatalogFailure::Malformed(_)));
    }
    let signer = Signer::new();
    let mut moved = serde_json::to_value(index()).unwrap();
    let adapter = moved["adapters"][0].clone();
    moved["plugins"].as_array_mut().unwrap().push(adapter);
    let bytes = serde_json::to_vec(&moved).unwrap();
    assert!(matches!(
        signed(&signer, &bytes),
        Err(CatalogFailure::Malformed(_))
    ));
    let mut moved = serde_json::to_value(index()).unwrap();
    let plugin = moved["plugins"][0].clone();
    moved["adapters"].as_array_mut().unwrap().push(plugin);
    let bytes = serde_json::to_vec(&moved).unwrap();
    assert!(matches!(
        signed(&signer, &bytes),
        Err(CatalogFailure::Malformed(_))
    ));
}

#[test]
fn an_adapter_whose_name_or_hooks_would_end_up_in_a_path_is_refused() {
    for name in ["../claude", "claude/../../x", "Claude", "", "%2e%2e"] {
        let failure = refused(|index| index.adapters[0].identifier = name.to_owned());
        assert!(matches!(failure, CatalogFailure::Malformed(_)), "{name:?}");
    }
    for target in [
        "/etc/zshrc",
        "../.zshrc",
        ".claude/../../.zshrc",
        "~/.claude/settings.json",
        ".claude/settings.json\n",
        "",
    ] {
        let failure = refused(|index| index.adapters[0].hooks[0].target = target.to_owned());
        assert!(
            matches!(failure, CatalogFailure::Malformed(_)),
            "{target:?}"
        );
    }
    let changes: [fn(&mut CatalogIndex); 9] = [
        |index| index.adapters[0].version = "0.2".to_owned(),
        |index| index.adapters[0].version = "0.2.0/../../x".to_owned(),
        |index| index.adapters[0].sha256 = "00".to_owned(),
        |index| index.adapters[0].hooks[0].sha256 = "hooks".to_owned(),
        |index| index.adapters[0].size = 0,
        |index| index.adapters[0].size = 64 * 1024 * 1024,
        |index| index.adapters[0].tool.program = "/usr/bin/claude".to_owned(),
        |index| index.adapters[0].display_name = "Claude\u{202e}".to_owned(),
        |index| {
            let hook = index.adapters[0].hooks[0].clone();
            index.adapters[0].hooks.push(hook);
        },
    ];
    for change in changes {
        assert!(matches!(refused(change), CatalogFailure::Malformed(_)));
    }
}

#[test]
fn an_index_that_lists_an_adapter_it_revokes_or_one_twice_is_refused() {
    let changes: [fn(&mut CatalogIndex); 2] = [
        |index| index.revoked[0].sha256 = index.adapters[0].sha256.clone(),
        |index| {
            let again = index.adapters[0].clone();
            index.adapters.push(again);
        },
    ];
    for change in changes {
        assert!(matches!(refused(change), CatalogFailure::Malformed(_)));
    }
    let failure = refused(|index| {
        index.adapters = (0..65)
            .map(|number| {
                let mut adapter = index.adapters[0].clone();
                adapter.identifier = format!("adapter-{number}");
                adapter
            })
            .collect();
    });
    assert!(matches!(failure, CatalogFailure::Malformed(_)));
}

#[test]
fn an_index_that_lists_a_module_it_revokes_or_a_plugin_twice_is_refused() {
    let changes: [fn(&mut CatalogIndex); 3] = [
        |index| index.revoked[0].sha256 = index.plugins[0].sha256.clone(),
        |index| index.plugins[1].identifier = "status".to_owned(),
        |index| index.sequence = 0,
    ];
    for change in changes {
        assert!(matches!(refused(change), CatalogFailure::Malformed(_)));
    }
}

#[test]
fn an_index_with_more_entries_than_fit_is_refused() {
    let failure = refused(|index| {
        index.plugins = (0..257)
            .map(|number| entry(&format!("plugin-{number}")))
            .collect();
    });

    assert!(matches!(failure, CatalogFailure::Malformed(_)));
}
