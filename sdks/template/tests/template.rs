use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, Indicator, LoadedPlugin, Question, Recorded, Row, StageStatus,
    TemporaryFolder,
};

const PACKAGE: &str = "blossom-template";

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_for_nothing_and_says_it_is_ready() {
    let home = TemporaryFolder::new(PACKAGE);
    let loaded = LoadedPlugin::start(PACKAGE, home.path(), Arc::new(Recorded::new([])));

    assert_eq!(loaded.description().display_name, "Template");
    assert_eq!(loaded.description().asks, Access::default());
    assert_eq!(
        loaded.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(Indicator {
            label: "Template".to_owned(),
            value: "Ready".to_owned(),
        })))
    );
    let Ok(Answer::Panel(panel)) = loaded.ask(Question::Panel, &Access::default()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(
        panel.blocks,
        [Block::Rows(vec![Row {
            title: "Ready".to_owned(),
            subtitle: None,
            value: None,
            status: Some(StageStatus::Completed),
        }])]
    );
}
