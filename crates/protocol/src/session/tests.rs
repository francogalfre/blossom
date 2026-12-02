use serde_json::json;

use super::*;

#[test]
fn the_terminal_of_a_session_is_an_object_of_optional_fields() {
    let change: SessionChange = serde_json::from_value(json!({
        "sessionUpdate": "session_info_update",
        "terminal": {
            "device": "/dev/ttys004",
            "processes": [4821, 4790],
            "bundleIdentifier": "com.googlecode.iterm2",
            "itermSession": "w0t1p0:6F0E",
            "tmuxPane": "%3",
            "zed": true
        }
    }))
    .unwrap();

    assert_eq!(
        change,
        SessionChange::SessionInfoUpdate {
            title: None,
            branch: None,
            project: None,
            terminal: Some(Box::new(SessionTerminal {
                device: Some("/dev/ttys004".to_owned()),
                processes: vec![4821, 4790],
                bundle_identifier: Some("com.googlecode.iterm2".to_owned()),
                iterm_session: Some("w0t1p0:6F0E".to_owned()),
                tmux_pane: Some("%3".to_owned()),
                zed: true,
                ..SessionTerminal::default()
            })),
        }
    );
}

#[test]
fn a_terminal_the_host_cannot_read_is_dropped_and_the_rest_of_the_update_stays() {
    for terminal in [
        json!({ "processes": [-1] }),
        json!("iTerm"),
        json!({ "zed": "yes" }),
    ] {
        let change: SessionChange = serde_json::from_value(json!({
            "sessionUpdate": "session_info_update",
            "title": "Refactor the reducer",
            "terminal": terminal
        }))
        .unwrap();

        assert_eq!(
            change,
            SessionChange::SessionInfoUpdate {
                title: Some("Refactor the reducer".to_owned()),
                branch: None,
                project: None,
                terminal: None,
            }
        );
    }
}
