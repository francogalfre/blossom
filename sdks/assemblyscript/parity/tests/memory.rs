use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Indicator, LoadedPlugin, Question, Recorded, TemporaryFolder,
};

const ATTEMPTS_UNDER_LOAD: usize = 3;

#[test]
fn a_plugin_reads_a_large_file_many_times_in_one_call_without_running_out_of_memory() {
    let home = TemporaryFolder::new("parity-memory");
    fs::create_dir(home.path().join("granted")).unwrap();
    fs::write(
        home.path().join("granted/bulky.txt"),
        "x".repeat(1024 * 1024),
    )
    .unwrap();
    let memory = LoadedPlugin::start(
        "@blossom/assemblyscript-memory",
        home.path(),
        Arc::new(Recorded::new([])),
    );
    let access = Access {
        hosts: BTreeSet::new(),
        paths: BTreeSet::from(["~/granted".to_owned()]),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
    };
    let read = Ok(Answer::Indicator(Some(Indicator {
        label: "Memory".to_owned(),
        value: "read 12 times".to_owned(),
    })));

    let answers: Vec<_> = (0..ATTEMPTS_UNDER_LOAD)
        .map(|_| memory.ask(Question::Indicator, &access))
        .collect();

    assert!(
        answers.contains(&read),
        "it ran out every time: {answers:?}"
    );
}
