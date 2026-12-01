use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, Indicator, LoadedPlugin, Question, Recorded, TemporaryFolder,
};

const PACKAGE: &str = "blossom-template";

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_for_nothing_and_says_it_is_ready() {
    let home = TemporaryFolder::new(PACKAGE);
    let template = LoadedPlugin::start(PACKAGE, home.path(), Arc::new(Recorded::new([])));

    assert_eq!(template.description().display_name, "Template");
    assert_eq!(template.description().asks, Access::default());
    assert_eq!(
        template.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(Indicator {
            label: "Template".to_owned(),
            value: "Ready".to_owned(),
        })))
    );
    let Ok(Answer::Panel(panel)) = template.ask(Question::Panel, &Access::default()) else {
        panic!("the panel was not answered");
    };
    assert_eq!(panel.blocks, [Block::Chips(vec!["Ready".to_owned()])]);
}
