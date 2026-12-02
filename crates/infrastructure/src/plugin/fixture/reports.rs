use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Answer, Changes, PluginDescription, PluginFailure, PluginIdentifier, PluginReport, Question,
};
use blossom_application::ports::EventSink;

const PATIENCE: Duration = Duration::from_secs(60);

pub(in crate::plugin) struct Reports(Receiver<PluginReport>);

impl Reports {
    pub(in crate::plugin) fn next(&self) -> PluginReport {
        self.0
            .recv_timeout(PATIENCE)
            .expect("the host reported nothing")
    }

    pub(in crate::plugin) fn within(&self, time: Duration) -> Option<PluginReport> {
        self.0.recv_timeout(time).ok()
    }

    pub(in crate::plugin) fn described(
        &self,
        count: usize,
    ) -> BTreeMap<PluginIdentifier, Result<PluginDescription, PluginFailure>> {
        (0..count)
            .map(|_| match self.next() {
                PluginReport::Described {
                    identifier,
                    outcome,
                } => (identifier, outcome),
                other => panic!("the host reported {other:?}"),
            })
            .collect()
    }

    pub(in crate::plugin) fn answer(
        &self,
    ) -> (PluginIdentifier, Question, Result<Answer, PluginFailure>) {
        match self.next() {
            PluginReport::Answered {
                identifier,
                question,
                outcome,
                ..
            } => (identifier, question, outcome),
            other => panic!("the host reported {other:?}"),
        }
    }

    pub(in crate::plugin) fn changed(&self) -> (Result<Answer, PluginFailure>, Changes) {
        match self.next() {
            PluginReport::Answered {
                outcome, changes, ..
            } => (outcome, changes),
            other => panic!("the host reported {other:?}"),
        }
    }
}

pub(in crate::plugin) fn listening() -> (EventSink, Reports) {
    let (sender, receiver) = mpsc::channel();
    let sink: EventSink = Arc::new(move |events| {
        for event in events {
            if let Event::PluginReported(report) = event {
                let _ = sender.send(report);
            }
        }
    });
    (sink, Reports(receiver))
}
