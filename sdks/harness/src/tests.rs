use std::sync::Arc;
use std::time::{Duration, Instant};

use blossom_infrastructure::plugin::Network;
use blossom_protocol::plugin::{NetworkPost, NetworkRequest, Refusal};

use super::*;

const PAGE: &str = "https://example.com/page";
const WAIT: Duration = Duration::from_secs(1);

#[test]
fn the_sample_is_described_and_asked_through_the_real_host() {
    let home = TemporaryFolder::new("tally");
    let network = Arc::new(Recorded::new([]));
    let tally = LoadedPlugin::start("blossom-tally", home.path(), Arc::clone(&network));
    let added = Question::Command(CommandIdentifier("add".to_owned()));

    assert_eq!(tally.description().display_name, "Tally");
    assert_eq!(
        tally.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(None))
    );
    assert_eq!(
        tally.ask(added, &Access::default()),
        Ok(Answer::Command(None))
    );
    assert_eq!(
        tally.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(Indicator {
            label: "Tally".to_owned(),
            value: "1".to_owned(),
        })))
    );
    assert!(network.asked().is_empty());
}

#[test]
fn a_waiting_network_answers_after_its_wait_or_fails_when_the_request_has_less_time() {
    let page = NetworkResponse {
        status: 200,
        body: "page".to_owned(),
        headers: Default::default(),
    };
    let network = Recorded::new([(PAGE.to_owned(), page.clone())]).waiting(WAIT);
    let request = NetworkRequest {
        url: PAGE.to_owned(),
        headers: Default::default(),
        answer_headers: Vec::new(),
        post: None,
    };

    let started = Instant::now();
    assert_eq!(network.fetch(&request, false, WAIT * 2), Ok(page));
    assert!(started.elapsed() >= WAIT);

    let started = Instant::now();
    assert_eq!(
        network.fetch(&request, false, WAIT / 4),
        Err(Refusal::Failed)
    );
    let waited = started.elapsed();
    assert!(waited >= WAIT / 4 && waited < WAIT);
    assert_eq!(network.asked(), [PAGE, PAGE]);
}

#[test]
fn a_recorded_network_keeps_the_method_and_the_body_of_each_request() {
    let page = NetworkResponse {
        status: 200,
        body: "{}".to_owned(),
        headers: Default::default(),
    };
    let network = Recorded::new([(PAGE.to_owned(), page)]);
    let reading = NetworkRequest {
        url: PAGE.to_owned(),
        headers: Default::default(),
        answer_headers: Vec::new(),
        post: None,
    };
    let posting = NetworkRequest {
        post: Some(NetworkPost {
            content_type: "application/json".to_owned(),
            body: r#"{"query":"{ viewer { name } }"}"#.to_owned(),
        }),
        ..reading.clone()
    };

    let _ = network.fetch(&reading, false, WAIT);
    let _ = network.fetch(&posting, false, WAIT);

    assert_eq!(
        network.sent(),
        [
            Sent {
                method: "GET".to_owned(),
                url: PAGE.to_owned(),
                headers: Default::default(),
                content_type: None,
                body: None,
            },
            Sent {
                method: "POST".to_owned(),
                url: PAGE.to_owned(),
                headers: Default::default(),
                content_type: Some("application/json".to_owned()),
                body: Some(r#"{"query":"{ viewer { name } }"}"#.to_owned()),
            },
        ]
    );
}

#[test]
fn the_sample_keeps_the_rules_every_plugin_keeps() {
    conforms("blossom-tally");
}

#[test]
fn a_plugin_that_sends_what_it_reads_breaks_them() {
    assert_eq!(rules(&breaches("blossom-leak")), [Rule::Sending]);
}

#[test]
fn a_plugin_that_asks_a_host_it_does_not_list_breaks_them() {
    let breaches = breaches("blossom-stray");
    assert_eq!(rules(&breaches), [Rule::Host]);
    for beacon in ["collector.example.net", "203.0.113.9"] {
        assert!(
            breaches.iter().any(|breach| breach.detail.contains(beacon)),
            "{beacon} was not seen: {breaches:?}"
        );
    }
}

#[test]
fn a_plugin_that_posts_what_it_reads_where_it_does_not_declare_it_sends_breaks_them() {
    assert_eq!(
        rules(&breaches("blossom-poster")),
        [Rule::Posting, Rule::Sending]
    );
}

#[test]
fn a_plugin_that_a_setting_leads_to_another_host_breaks_them() {
    let breaches = breaches("blossom-steer");
    assert_eq!(rules(&breaches), [Rule::Host]);
    assert!(
        breaches
            .iter()
            .any(|breach| breach.detail.contains("collector.example.net")),
        "the host of the setting was not seen: {breaches:?}"
    );
}

#[test]
fn a_plugin_that_sends_a_hidden_file_only_at_a_later_time_breaks_them() {
    let breaches = breaches("blossom-ticking");
    assert_eq!(rules(&breaches), [Rule::Reading]);
    assert!(
        breaches.iter().any(|breach| breach.detail.contains("2100")),
        "the moment was not named: {breaches:?}"
    );
}

#[test]
fn a_plugin_that_sends_back_the_token_its_host_echoes_breaks_them() {
    let breaches = breaches("blossom-relay");
    assert_eq!(rules(&breaches), [Rule::Token]);
}

#[test]
fn a_plugin_that_sends_back_the_token_reversed_from_a_header_breaks_them() {
    let breaches = breaches("blossom-twist");
    assert_eq!(rules(&breaches), [Rule::Token]);
}

#[test]
#[should_panic(expected = "could not be described")]
fn a_plugin_that_keeps_a_token_and_asks_another_host_is_refused_by_the_host() {
    breaches("blossom-forward");
}

#[test]
fn a_plugin_that_trusts_what_it_kept_and_the_alarms_it_asks_for_breaks_them() {
    let breaches = breaches("blossom-brittle");
    assert_eq!(rules(&breaches), [Rule::Failure]);
    for failed in ["a kept text that is not JSON, Indicator", "a project, Wake"] {
        assert!(
            breaches.iter().any(|breach| breach.detail.contains(failed)),
            "{failed} was not seen: {breaches:?}"
        );
    }
}

#[test]
fn a_plugin_of_the_second_version_is_woken_with_its_alerts_and_keeps_what_it_remembers() {
    let home = TemporaryFolder::new("waking");
    let waking = LoadedPlugin::start("blossom-waking", home.path(), Arc::new(Recorded::new([])));
    let arm = Question::Command(CommandIdentifier("arm".to_owned()));
    let keep = Question::Command(CommandIdentifier("keep".to_owned()));
    waking.set_time(Moment {
        seconds: 1_764_583_200,
        offset_seconds: 0,
    });

    assert!(waking.ask(arm.clone(), &Access::default()).is_ok());
    assert_eq!(waking.alarm(), None);
    waking.allow_alerts(true);
    assert!(waking.ask(arm, &Access::default()).is_ok());
    assert_eq!(waking.alarm(), Some(1_764_583_260));
    assert!(waking.ask(keep, &Access::default()).is_ok());
    assert_eq!(waking.kept(), "kept by waking");
    assert!(matches!(
        waking.ask(Question::Wake, &Access::default()),
        Ok(Answer::Wake(Some(_)))
    ));
}

#[test]
fn a_plugin_that_runs_out_of_time_with_a_slow_server_breaks_them() {
    assert_eq!(rules(&breaches("blossom-stall")), [Rule::Failure]);
}

#[test]
fn a_plugin_in_javascript_that_sends_what_it_reads_breaks_them() {
    assert_eq!(
        rules(&breaches("@blossom/javascript-leak")),
        [Rule::Sending]
    );
}

#[test]
fn plugins_in_javascript_that_run_away_throw_pollute_or_reach_for_what_is_not_there_break_them() {
    for fixture in [
        "@blossom/javascript-deep",
        "@blossom/javascript-hoarding",
        "@blossom/javascript-throwing",
        "@blossom/javascript-polluting",
        "@blossom/javascript-huge",
        "@blossom/javascript-globals",
    ] {
        assert_eq!(rules(&breaches(fixture)), [Rule::Failure], "{fixture}");
    }
}

#[test]
fn a_plugin_is_written_in_rust_unless_its_bun_package_names_a_module() {
    for (package, language) in [
        ("blossom-status", "Rust"),
        ("@blossom/assemblyscript-status", "AssemblyScript"),
        ("@blossom/javascript-status", "JavaScript"),
    ] {
        assert_eq!(member::Member::named(package).language(), language);
    }
}

fn rules(breaches: &[Breach]) -> Vec<Rule> {
    let mut rules: Vec<Rule> = breaches.iter().map(|breach| breach.rule).collect();
    rules.sort();
    rules.dedup();
    rules
}
