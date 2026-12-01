use std::sync::Arc;

use super::*;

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
