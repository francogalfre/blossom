use blossom_protocol::plugin::HostReply;
use serde_json::json;

use super::*;

#[test]
fn a_manifest_of_the_second_version_asks_for_alerts_and_reads_one_of_the_first() {
    let first = json!({ "contractVersion": 1, "displayName": "Tally" });
    let second = json!({
        "contractVersion": 2,
        "displayName": "Focus",
        "logo": { "catalog": 7 },
        "permissions": { "alerts": true }
    });

    let read: PluginManifest = serde_json::from_value(first).unwrap();
    let asking: PluginManifest = serde_json::from_value(second).unwrap();

    assert!(!read.permissions.alerts);
    assert!(asking.permissions.alerts);
    assert_eq!(asking.logo, None);
    assert_eq!(asking.contract_version, CONTRACT_VERSION);
}

#[test]
fn a_manifest_names_the_hosts_it_links_to_apart_from_those_it_reaches() {
    let linking: PluginManifest = serde_json::from_value(json!({
        "contractVersion": 2,
        "displayName": "Reviews",
        "permissions": {
            "network": { "hosts": ["api.github.com"] },
            "links": ["github.com"]
        }
    }))
    .unwrap();

    assert_eq!(linking.permissions.links, ["github.com"]);
    assert_eq!(
        linking.permissions.network.map(|network| network.hosts),
        Some(vec!["api.github.com".to_owned()])
    );
    let written = serde_json::to_value(Permissions::default()).unwrap();
    assert!(written.get("links").is_none());
}

#[test]
fn a_timer_counts_down_to_a_moment_or_up_from_one() {
    let indicator: Indicator = serde_json::from_value(json!({
        "label": "Focus",
        "value": "Over",
        "timer": { "until": 1_764_583_200 }
    }))
    .unwrap();
    let block: Block = serde_json::from_value(json!({
        "block": "timers",
        "timers": [{ "title": "Since the start", "timer": { "since": 1_764_580_000 } }]
    }))
    .unwrap();

    assert_eq!(indicator.timer, Some(Timer::Until(1_764_583_200)));
    assert_eq!(
        block,
        Block::Timers {
            timers: vec![TimedRow {
                title: "Since the start".to_owned(),
                subtitle: None,
                timer: Timer::Since(1_764_580_000),
            }]
        }
    );
    assert!(serde_json::from_value::<Timer>(json!({ "until": 1, "since": 2 })).is_err());
}

#[test]
fn a_wake_answers_with_an_alert_or_nothing_and_the_host_keeps_an_alarm_and_a_text() {
    let alerting: Awakening = serde_json::from_value(json!({
        "alert": { "title": "Focus is over", "detail": "Take 5 minutes" }
    }))
    .unwrap();
    let quiet: Awakening = serde_json::from_value(json!({})).unwrap();
    let alarm: Alarm = serde_json::from_value(json!({ "at": 1_764_583_200 })).unwrap();
    let cleared: Alarm = serde_json::from_value(json!({})).unwrap();
    let kept: HostReply<KeptText> =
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
        HostReply::Answered(KeptText {
            text: "{}".to_owned()
        })
    );
}

#[test]
fn the_schema_carries_both_versions_every_export_and_every_function_of_the_host() {
    let schema = serde_json::to_value(plugin_schema()).unwrap();
    let version = &schema["$defs"]["PluginManifest"]["properties"]["contractVersion"];

    assert_eq!(
        version["minimum"],
        blossom_protocol::plugin::CONTRACT_VERSION
    );
    assert_eq!(version["maximum"], CONTRACT_VERSION);
    for export in ["describe", "indicator", "command", "panel", "wake"] {
        assert!(
            schema["properties"][export]["properties"]["output"].is_object(),
            "{export}"
        );
    }
    for function in ["fetch", "read", "list", "alarm", "remember"] {
        assert!(
            schema["hostFunctions"][function]["input"].is_object(),
            "{function}"
        );
    }
    for function in ["now", "settings", "recall"] {
        assert!(
            schema["hostFunctions"][function].get("input").is_none(),
            "{function}"
        );
    }
    assert_eq!(
        schema["$defs"]["KeptText"]["properties"]["text"]["maxLength"],
        MAXIMUM_KEPT_LENGTH
    );
    assert_eq!(
        schema["$defs"]["Timer"]["oneOf"][0]["properties"]["until"]["maximum"],
        LATEST_MOMENT
    );
}
