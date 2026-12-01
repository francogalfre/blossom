use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, LoadedPlugin, Meter, Panel, PluginFailure, Progress, Question, Recorded,
    SettingKey, TemporaryFolder,
};

const LARGEST_EXACT: u64 = (1 << 53) - 1;

#[test]
fn a_plugin_in_javascript_sends_whole_numbers_up_to_what_it_holds_exactly_and_refuses_past_them() {
    let home = TemporaryFolder::new("parity-numbers");
    let numbers = LoadedPlugin::start(
        "@blossom/javascript-numbers",
        home.path(),
        Arc::new(Recorded::new([])),
    );

    for amount in [1, LARGEST_EXACT] {
        assert_eq!(
            numbers.ask(Question::Panel, &set(&amount.to_string())),
            Ok(Answer::Panel(metered(amount)))
        );
    }
    for amount in [
        (LARGEST_EXACT + 1).to_string(),
        u64::MAX.to_string(),
        "-1".to_owned(),
        "1.5".to_owned(),
    ] {
        assert!(
            matches!(
                numbers.ask(Question::Panel, &set(&amount)),
                Err(PluginFailure::Unreadable(detail)) if detail.contains("2^53 - 1")
            ),
            "{amount}"
        );
    }
    assert_eq!(
        numbers.ask(Question::Panel, &set(&format!("raw:{}", u64::MAX))),
        Ok(Answer::Panel(metered(u64::MAX)))
    );
    assert!(matches!(
        numbers.ask(Question::Panel, &set("raw:18446744073709551616")),
        Err(PluginFailure::Invalid(_))
    ));
}

fn set(amount: &str) -> Access {
    Access {
        settings: [(SettingKey("amount".to_owned()), amount.to_owned())].into(),
        ..Access::default()
    }
}

fn metered(amount: u64) -> Panel {
    Panel {
        title: "Numbers".to_owned(),
        subtitle: None,
        blocks: vec![Block::Meters(vec![Meter {
            label: "Amount".to_owned(),
            value: None,
            progress: Progress::new(amount, amount),
        }])],
    }
}
