use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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
    generation: u64,
    questions: SyncSender<Asked>,
    is_thrown_away: Arc<AtomicBool>,
}

struct Asked {
    question: Question,
    sink: EventSink,
}

impl Worker {
    pub(super) fn start(identifier: PluginIdentifier, generation: u64, module: PathBuf) -> Self {
        let (questions, waiting) = mpsc::sync_channel(WAITING_QUESTIONS);
        let is_thrown_away = Arc::new(AtomicBool::new(false));
        let serving = Serving {
            identifier,
            generation,
            module,
            is_thrown_away: Arc::clone(&is_thrown_away),
        };
        thread::spawn(move || serving.serve(&waiting));
        Self {
            generation,
            questions,
            is_thrown_away,
        }
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation
    }

    pub(super) fn ask(&self, question: Question, sink: EventSink) -> Result<(), Question> {
        self.questions
            .try_send(Asked { question, sink })
            .map_err(|refused| match refused {
                TrySendError::Full(asked) | TrySendError::Disconnected(asked) => asked.question,
            })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.is_thrown_away.store(true, Ordering::Relaxed);
    }
}

pub(super) fn answered(
    identifier: PluginIdentifier,
    generation: u64,
    question: Question,
    outcome: Result<Answer, PluginFailure>,
) -> Event {
    Event::PluginReported(PluginReport::Answered {
        identifier,
        generation,
        question,
        outcome,
    })
}

struct Serving {
    identifier: PluginIdentifier,
    generation: u64,
    module: PathBuf,
    is_thrown_away: Arc<AtomicBool>,
}

impl Serving {
    fn serve(&self, waiting: &Receiver<Asked>) {
        let mut sandbox = None;
        for asked in waiting {
            if self.is_thrown_away.load(Ordering::Relaxed) {
                return;
            }
            let attempt = panic::catch_unwind(AssertUnwindSafe(|| {
                answer(&mut sandbox, &self.module, &asked.question)
            }));
            let outcome =
                attempt.unwrap_or_else(|_| Err(PluginFailure::Unreadable(ABANDONED.to_owned())));
            if outcome.is_err() {
                sandbox = None;
            }
            let report = answered(
                self.identifier.clone(),
                self.generation,
                asked.question,
                outcome,
            );
            let _ = panic::catch_unwind(AssertUnwindSafe(|| (asked.sink)(vec![report])));
        }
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
