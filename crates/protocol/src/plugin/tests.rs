use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::logo::Logo;
use crate::session::StageStatus;

#[test]
fn a_manifest_names_its_contributions_in_camel_case() {
    let wire = json!({
        "contractVersion": 1,
        "displayName": "Tally",
        "logo": { "catalog": "tally" },
        "contributions": {
            "indicator": true,
            "commands": [{ "commandId": "add", "title": "Add one" }],
            "panel": true
        }
    });

    let manifest: PluginManifest = serde_json::from_value(wire.clone()).unwrap();

    assert_eq!(
        manifest,
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Tally".to_owned(),
            logo: Some(Logo::Catalog("tally".to_owned())),
            contributions: Contributions {
                has_indicator: true,
                commands: vec![Command {
                    command_identifier: "add".to_owned(),
                    title: "Add one".to_owned(),
                }],
                has_panel: true,
            },
            permissions: Permissions::default(),
            settings: Vec::new(),
        }
    );
    let mut written = serde_json::to_value(manifest).unwrap();
    assert_eq!(written["permissions"], json!({}));
    written.as_object_mut().unwrap().remove("permissions");
    assert_eq!(written, wire);
}

#[test]
fn an_indicator_is_a_label_and_a_value_or_nothing() {
    let indicator: Option<Indicator> =
        serde_json::from_value(json!({ "label": "Tally", "value": "3" })).unwrap();
    let nothing: Option<Indicator> = serde_json::from_value(Value::Null).unwrap();

    assert_eq!(
        indicator,
        Some(Indicator {
            label: "Tally".to_owned(),
            value: "3".to_owned(),
        })
    );
    assert_eq!(nothing, None);
}

#[test]
fn a_command_is_invoked_by_its_identifier_and_may_answer_with_a_panel() {
    let invocation = CommandInvocation {
        command_identifier: "reset".to_owned(),
    };
    let silent: CommandResult = serde_json::from_value(json!({})).unwrap();
    let shown: CommandResult =
        serde_json::from_value(json!({ "panel": { "title": "Tally" } })).unwrap();

    assert_eq!(
        serde_json::to_value(invocation).unwrap(),
        json!({ "commandId": "reset" })
    );
    assert_eq!(silent, CommandResult::default());
    assert_eq!(
        shown.panel,
        Some(Panel {
            title: "Tally".to_owned(),
            subtitle: None,
            blocks: Vec::new(),
        })
    );
}

#[test]
fn a_panel_is_a_header_and_blocks_of_six_kinds() {
    let wire = json!({
        "title": "Tally",
        "subtitle": "Counted since Blossom started",
        "blocks": [
            { "block": "rows", "rows": [{ "title": "Count", "value": "3", "status": "in_progress" }] },
            { "block": "chips", "chips": [{ "label": "Kept in memory" }] },
            { "block": "code", "text": "|||" },
            { "block": "buttons", "buttons": [{ "label": "Add one", "commandId": "add" }] },
            { "block": "meters", "meters": [
                { "label": "Today", "value": "3 of 10", "progress": { "completed": 3, "total": 10 } },
                { "label": "Counting" }
            ] },
            { "block": "links", "links": [{ "label": "Open the count", "url": "https://example.com/count" }] }
        ]
    });

    let panel: Panel = serde_json::from_value(wire.clone()).unwrap();

    assert_eq!(
        panel.blocks,
        [
            Block::Rows {
                rows: vec![Row {
                    title: "Count".to_owned(),
                    subtitle: None,
                    value: Some("3".to_owned()),
                    status: Some(StageStatus::InProgress),
                }],
            },
            Block::Chips {
                chips: vec![Chip {
                    label: "Kept in memory".to_owned(),
                }],
            },
            Block::Code {
                text: "|||".to_owned(),
            },
            Block::Buttons {
                buttons: vec![Button {
                    label: "Add one".to_owned(),
                    command_identifier: "add".to_owned(),
                }],
            },
            Block::Meters {
                meters: vec![
                    Meter {
                        label: "Today".to_owned(),
                        value: Some("3 of 10".to_owned()),
                        progress: Some(Progress {
                            completed: 3,
                            total: 10,
                        }),
                    },
                    Meter {
                        label: "Counting".to_owned(),
                        value: None,
                        progress: None,
                    },
                ],
            },
            Block::Links {
                links: vec![Link {
                    label: "Open the count".to_owned(),
                    url: "https://example.com/count".to_owned(),
                }],
            },
        ]
    );
    assert_eq!(serde_json::to_value(panel).unwrap(), wire);
}

#[test]
fn a_state_outside_the_five_of_a_stage_cannot_be_read() {
    for status in ["needs_you", "waiting", "warning", "red", "", "COMPLETED"] {
        let row = json!({ "title": "Build", "status": status });

        assert!(serde_json::from_value::<Row>(row).is_err(), "{status}");
    }
}

#[test]
fn a_progress_is_two_whole_numbers_from_zero() {
    for progress in [
        r#"{ "completed": -1, "total": 10 }"#,
        r#"{ "completed": 0.5, "total": 1 }"#,
        r#"{ "completed": 1, "total": 1e309 }"#,
        r#"{ "completed": 1, "total": -0.0 }"#,
        r#"{ "completed": 18446744073709551616, "total": 1 }"#,
        r#"{ "completed": "NaN", "total": 1 }"#,
        r#"{ "completed": NaN, "total": 1 }"#,
        r#"{ "completed": 1 }"#,
        "0.5",
    ] {
        assert!(
            serde_json::from_str::<Progress>(progress).is_err(),
            "{progress}"
        );
    }
    let unknown: Meter =
        serde_json::from_value(json!({ "label": "Working", "progress": null })).unwrap();
    assert_eq!(unknown.progress, None);
}

#[test]
fn a_block_of_a_kind_blossom_does_not_have_cannot_be_read() {
    for block in [
        json!({ "block": "image", "url": "https://example.com/chart.png" }),
        json!({ "block": "markup", "html": "<b>3</b>" }),
        json!({ "html": "<b>3</b>" }),
    ] {
        assert!(
            serde_json::from_value::<Block>(block.clone()).is_err(),
            "{block}"
        );
    }
}

#[test]
fn a_style_on_a_part_is_not_kept() {
    let styled = json!({
        "title": "Count",
        "color": "#ff0000",
        "font": "Comic Sans",
        "keycap": "A",
        "primary": true,
        "icon": "lock.shield"
    });
    let meter = json!({ "label": "Used", "color": "#ff0000", "size": 40 });
    let link = json!({ "label": "Open", "url": "https://example.com", "opensAtOnce": true });

    let row: Row = serde_json::from_value(styled).unwrap();
    let meter: Meter = serde_json::from_value(meter).unwrap();
    let link: Link = serde_json::from_value(link).unwrap();

    assert_eq!(
        serde_json::to_value(row).unwrap(),
        json!({ "title": "Count" })
    );
    assert_eq!(
        serde_json::to_value(meter).unwrap(),
        json!({ "label": "Used" })
    );
    assert_eq!(
        serde_json::to_value(link).unwrap(),
        json!({ "label": "Open", "url": "https://example.com" })
    );
}

#[test]
fn a_manifest_asks_for_the_hosts_and_the_paths_it_wants() {
    let wire = json!({
        "contractVersion": 1,
        "displayName": "Weather",
        "contributions": { "indicator": true, "commands": [], "panel": false },
        "permissions": {
            "network": { "hosts": ["api.example.com"] },
            "files": { "paths": ["~/.config/weather/place.json"] }
        }
    });

    let manifest: PluginManifest = serde_json::from_value(wire.clone()).unwrap();

    assert_eq!(
        manifest.permissions,
        Permissions {
            network: Some(NetworkPermission {
                hosts: vec!["api.example.com".to_owned()],
                sends: Vec::new(),
                credentials: Vec::new(),
                sends_with_credential: Vec::new(),
            }),
            files: Some(FilesPermission {
                paths: vec!["~/.config/weather/place.json".to_owned()],
                folders: Vec::new(),
            }),
        }
    );
    assert_eq!(serde_json::to_value(manifest).unwrap(), wire);
}

#[test]
fn a_manifest_may_name_folders_the_user_chooses_and_leave_out_its_paths() {
    let wire = json!({
        "contractVersion": 1,
        "displayName": "Branch",
        "permissions": {
            "files": { "folders": [{ "name": "repository", "title": "Repository" }] }
        }
    });

    let manifest: PluginManifest = serde_json::from_value(wire).unwrap();

    assert_eq!(
        manifest.permissions.files,
        Some(FilesPermission {
            paths: Vec::new(),
            folders: vec![FolderPermission {
                name: "repository".to_owned(),
                title: "Repository".to_owned(),
            }],
        })
    );
    assert_eq!(
        serde_json::to_value(&manifest).unwrap()["permissions"]["files"]["paths"],
        json!([])
    );
}

#[test]
fn the_host_answers_a_function_or_refuses_it_with_a_reason() {
    let answered: HostReply<NetworkResponse> =
        serde_json::from_value(json!({ "answered": { "status": 200, "body": "sunny" } })).unwrap();
    let refused = HostReply::<FileContent>::Refused(Refusal::NotGranted);

    assert_eq!(
        answered,
        HostReply::Answered(NetworkResponse {
            status: 200,
            body: "sunny".to_owned(),
            headers: BTreeMap::new(),
        })
    );
    assert_eq!(
        serde_json::to_value(refused).unwrap(),
        json!({ "refused": "not_granted" })
    );
    assert_eq!(
        serde_json::from_value::<NetworkRequest>(json!({ "url": "https://example.com" }))
            .unwrap()
            .headers
            .len(),
        0
    );
}

#[test]
fn a_request_names_the_headers_it_wants_back_and_an_older_answer_has_none() {
    let request = NetworkRequest {
        url: "https://api.github.com/".to_owned(),
        headers: BTreeMap::new(),
        answer_headers: vec!["x-ratelimit-remaining".to_owned()],
        post: None,
    };
    let wire = json!({
        "url": "https://api.github.com/",
        "headers": {},
        "answerHeaders": ["x-ratelimit-remaining"]
    });

    assert_eq!(serde_json::to_value(&request).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<NetworkRequest>(json!({ "url": "https://api.github.com/" }))
            .unwrap()
            .answer_headers,
        Vec::<String>::new()
    );
    let answered: NetworkResponse = serde_json::from_value(json!({
        "status": 200,
        "body": "",
        "headers": { "x-ratelimit-remaining": "59" }
    }))
    .unwrap();
    assert_eq!(answered.headers["x-ratelimit-remaining"], "59");
    let older: NetworkResponse =
        serde_json::from_value(json!({ "status": 200, "body": "" })).unwrap();
    assert!(older.headers.is_empty());
}

#[test]
fn a_folder_is_listed_as_entries_with_their_kind_size_and_time() {
    let listed: HostReply<FolderContent> = serde_json::from_value(json!({
        "answered": {
            "entries": [
                { "name": "notes.md", "kind": "file", "size": 12, "modifiedSeconds": 1700000000 },
                { "name": ".git", "kind": "folder", "size": 0, "modifiedSeconds": 0 },
                { "name": "link", "kind": "other", "size": 0, "modifiedSeconds": 0 }
            ]
        }
    }))
    .unwrap();

    let HostReply::Answered(FolderContent { entries }) = listed else {
        panic!("the listing was not answered");
    };
    assert_eq!(
        entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.kind))
            .collect::<Vec<_>>(),
        [
            ("notes.md", EntryKind::File),
            (".git", EntryKind::Folder),
            ("link", EntryKind::Other),
        ]
    );
    assert_eq!(
        (entries[0].size, entries[0].modified_seconds),
        (12, 1_700_000_000)
    );
    let schema = serde_json::to_value(crate::plugin_schema()).unwrap();
    assert!(schema["hostFunctions"]["list"]["output"].is_object());
}

#[test]
fn the_time_is_seconds_since_1970_and_the_offset_of_the_local_time() {
    let now: HostReply<Moment> = serde_json::from_value(json!({
        "answered": { "seconds": 1_796_126_400u64, "offsetSeconds": -10_800 }
    }))
    .unwrap();

    assert_eq!(
        now,
        HostReply::Answered(Moment {
            seconds: 1_796_126_400,
            offset_seconds: -10_800,
        })
    );
    let schema = serde_json::to_value(crate::plugin_schema()).unwrap();
    assert!(schema["hostFunctions"]["now"]["output"].is_object());
    assert!(schema["hostFunctions"]["now"].get("input").is_none());
}

#[test]
fn the_version_of_a_manifest_is_read_without_the_rest() {
    let later = json!({ "contractVersion": 2, "name": "Later", "contributions": 7 });

    let versioned: Versioned = serde_json::from_value(later).unwrap();

    assert_eq!(versioned.contract_version, 2);
    assert!(serde_json::from_value::<Versioned>(json!({ "displayName": "Old" })).is_err());
}

#[test]
fn the_schema_carries_the_version_and_the_shape_of_a_command_identifier() {
    let schema = serde_json::to_value(crate::plugin_schema()).unwrap();
    let version = &schema["$defs"]["PluginManifest"]["properties"]["contractVersion"];

    assert_eq!(version["minimum"], CONTRACT_VERSION);
    assert_eq!(version["maximum"], second::CONTRACT_VERSION);
    for definition in ["Command", "Button", "CommandInvocation"] {
        assert_eq!(
            schema["$defs"][definition]["properties"]["commandId"]["pattern"],
            "^[a-z0-9][a-z0-9._-]{0,63}$",
            "{definition}"
        );
    }
}

#[test]
fn the_schema_carries_the_states_of_a_row_the_progress_of_a_meter_and_the_form_of_a_link() {
    let schema = serde_json::to_value(crate::plugin_schema()).unwrap();
    let definitions = &schema["$defs"];

    assert_eq!(
        definitions["StageStatus"]["enum"],
        json!(["pending", "in_progress", "completed", "failed", "skipped"])
    );
    assert_eq!(definitions["Progress"]["properties"]["total"]["minimum"], 1);
    assert_eq!(
        definitions["Link"]["properties"]["url"]["maxLength"],
        MAXIMUM_LINK_LENGTH
    );
    assert_eq!(
        definitions["Link"]["properties"]["url"]["pattern"],
        "^https://[a-z0-9]([a-z0-9.-]{0,251}[a-z0-9])?([/?#][!-~]*)?$"
    );
}

#[test]
fn the_schema_describes_every_export() {
    let schema = serde_json::to_value(crate::plugin_schema()).unwrap();

    for export in ["describe", "indicator", "command", "panel", "wake"] {
        assert!(schema["properties"][export]["properties"]["output"].is_object());
    }
    assert!(schema["properties"]["command"]["properties"]["input"].is_object());
    for definition in ["PluginManifest", "Indicator", "Panel", "Block", "Logo"] {
        assert!(schema["$defs"][definition].is_object(), "{definition}");
    }
}

#[test]
fn a_post_carries_its_type_and_its_body_and_a_request_without_one_is_a_get() {
    let wire = json!({
        "url": "https://api.linear.app/graphql",
        "post": { "contentType": "application/json", "body": "{}" }
    });

    let request: NetworkRequest = serde_json::from_value(wire).unwrap();

    assert_eq!(
        request.post,
        Some(NetworkPost {
            content_type: "application/json".to_owned(),
            body: "{}".to_owned(),
        })
    );
    let reading: NetworkRequest =
        serde_json::from_value(json!({ "url": "https://api.linear.app/" })).unwrap();
    assert_eq!(reading.post, None);
    let permission: NetworkPermission =
        serde_json::from_value(json!({ "hosts": ["api.linear.app"] })).unwrap();
    assert!(permission.sends.is_empty());
}

#[test]
fn a_manifest_of_the_second_version_asks_for_alerts_and_reads_one_of_the_first() {
    let first = json!({ "contractVersion": 1, "displayName": "Tally" });
    let second = json!({
        "contractVersion": 2,
        "displayName": "Focus",
        "permissions": { "alerts": true }
    });

    let read: second::PluginManifest = serde_json::from_value(first).unwrap();
    let asking: second::PluginManifest = serde_json::from_value(second).unwrap();

    assert!(!read.permissions.alerts);
    assert!(asking.permissions.alerts);
    assert_eq!(asking.contract_version, second::CONTRACT_VERSION);
}

#[test]
fn a_timer_counts_down_to_a_moment_or_up_from_one() {
    let indicator: second::Indicator = serde_json::from_value(json!({
        "label": "Focus",
        "value": "Over",
        "timer": { "until": 1_764_583_200 }
    }))
    .unwrap();
    let block: second::Block = serde_json::from_value(json!({
        "block": "timers",
        "timers": [{ "title": "Since the start", "timer": { "since": 1_764_580_000 } }]
    }))
    .unwrap();

    assert_eq!(indicator.timer, Some(second::Timer::Until(1_764_583_200)));
    assert_eq!(
        block,
        second::Block::Timers {
            timers: vec![second::TimedRow {
                title: "Since the start".to_owned(),
                subtitle: None,
                timer: second::Timer::Since(1_764_580_000),
            }]
        }
    );
    assert!(serde_json::from_value::<second::Timer>(json!({ "until": 1, "since": 2 })).is_err());
}

#[test]
fn a_wake_answers_with_an_alert_or_nothing_and_the_host_keeps_an_alarm_and_a_text() {
    let alerting: second::Awakening = serde_json::from_value(json!({
        "alert": { "title": "Focus is over", "detail": "Take 5 minutes" }
    }))
    .unwrap();
    let quiet: second::Awakening = serde_json::from_value(json!({})).unwrap();
    let alarm: second::Alarm = serde_json::from_value(json!({ "at": 1_764_583_200 })).unwrap();
    let cleared: second::Alarm = serde_json::from_value(json!({})).unwrap();
    let kept: HostReply<second::KeptText> =
        serde_json::from_value(json!({ "answered": { "text": "{}" } })).unwrap();

    assert_eq!(
        alerting.alert.map(|alert| alert.detail),
        Some(Some("Take 5 minutes".to_owned()))
    );
    assert_eq!(quiet.alert, None);
    assert_eq!(alarm.at, Some(1_764_583_200));
    assert_eq!(cleared.at, None);
    assert_eq!(
        kept,
        HostReply::Answered(second::KeptText {
            text: "{}".to_owned()
        })
    );
    let schema = serde_json::to_value(crate::plugin_schema()).unwrap();
    for function in ["alarm", "remember"] {
        assert!(
            schema["hostFunctions"][function]["input"].is_object(),
            "{function}"
        );
    }
    assert!(schema["hostFunctions"]["recall"].get("input").is_none());
    assert_eq!(
        schema["$defs"]["KeptText"]["properties"]["text"]["maxLength"],
        MAXIMUM_KEPT_LENGTH
    );
}
