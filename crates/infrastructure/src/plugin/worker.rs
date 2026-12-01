use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Answer, PluginFailure, PluginIdentifier, PluginReport, Question,
};
use blossom_application::ports::EventSink;

use super::module;
use super::sandbox::Sandbox;

const WAITING_QUESTIONS: usize = 8;
const ABANDONED: &str = "the runtime gave up on the module";

pub(super) struct Worker {
    questions: SyncSender<Asked>,
}

struct Asked {
    question: Question,
    sink: EventSink,
}

impl Worker {
    pub(super) fn start(identifier: PluginIdentifier, module: PathBuf) -> Self {
        let (questions, waiting) = mpsc::sync_channel(WAITING_QUESTIONS);
        thread::spawn(move || serve(&identifier, &module, &waiting));
        Self { questions }
    }

    pub(super) fn ask(&self, question: Question, sink: EventSink) -> Result<(), Question> {
        self.questions
            .try_send(Asked { question, sink })
            .map_err(|refused| match refused {
                TrySendError::Full(asked) | TrySendError::Disconnected(asked) => asked.question,
            })
    }
}

pub(super) fn answered(
    identifier: PluginIdentifier,
    question: Question,
    outcome: Result<Answer, PluginFailure>,
) -> Event {
    Event::PluginReported(PluginReport::Answered {
        identifier,
        question,
        outcome,
    })
}

fn serve(identifier: &PluginIdentifier, module: &Path, waiting: &Receiver<Asked>) {
    let mut sandbox = None;
    for asked in waiting {
        let attempt = panic::catch_unwind(AssertUnwindSafe(|| {
            answer(&mut sandbox, module, &asked.question)
        }));
        let outcome =
            attempt.unwrap_or_else(|_| Err(PluginFailure::Unreadable(ABANDONED.to_owned())));
        if outcome.is_err() {
            sandbox = None;
        }
        (asked.sink)(answered(identifier.clone(), asked.question, outcome));
    }
}

fn answer(
    sandbox: &mut Option<Sandbox>,
    module: &Path,
    question: &Question,
) -> Result<Answer, PluginFailure> {
    let sandbox = match sandbox {
        Some(sandbox) => sandbox,
        None => sandbox.insert(Sandbox::open(module::read(module)?)?),
    };
    sandbox.ask(question)
}
