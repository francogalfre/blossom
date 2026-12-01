use std::sync::Arc;
use std::time::{Duration, Instant};

use blossom_infrastructure::plugin::Network;
use blossom_protocol::plugin::{NetworkRequest, Refusal};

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
    };

    let started = Instant::now();
    assert_eq!(network.get(&request, false, WAIT * 2), Ok(page));
    assert!(started.elapsed() >= WAIT);

    let started = Instant::now();
    assert_eq!(network.get(&request, false, WAIT / 4), Err(Refusal::Failed));
    let waited = started.elapsed();
    assert!(waited >= WAIT / 4 && waited < WAIT);
    assert_eq!(network.asked(), [PAGE, PAGE]);
}
