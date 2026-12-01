use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Access, Answer, PluginFailure, PluginIdentifier, PluginReport, Question,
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
    access: Access,
    sink: EventSink,
}

struct Linked {
    access: Access,
    sandbox: Sandbox,
}

impl Worker {
    pub(super) fn start(
        identifier: PluginIdentifier,
        module: PathBuf,
        home: Option<PathBuf>,
    ) -> Self {
        let (questions, waiting) = mpsc::sync_channel(WAITING_QUESTIONS);
        thread::spawn(move || serve(&identifier, &module, home.as_deref(), &waiting));
        Self { questions }
    }

    pub(super) fn ask(
        &self,
        question: Question,
        access: Access,
        sink: EventSink,
    ) -> Result<(), Question> {
        self.questions
            .try_send(Asked {
                question,
                access,
                sink,
            })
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

fn serve(
    identifier: &PluginIdentifier,
    module: &Path,
    home: Option<&Path>,
    waiting: &Receiver<Asked>,
) {
    let mut linked = None;
    for asked in waiting {
        let attempt = panic::catch_unwind(AssertUnwindSafe(|| {
            answer(&mut linked, module, home, &asked)
        }));
        let outcome =
            attempt.unwrap_or_else(|_| Err(PluginFailure::Unreadable(ABANDONED.to_owned())));
        if outcome.is_err() {
            linked = None;
        }
        (asked.sink)(answered(identifier.clone(), asked.question, outcome));
    }
}

fn answer(
    linked: &mut Option<Linked>,
    module: &Path,
    home: Option<&Path>,
    asked: &Asked,
) -> Result<Answer, PluginFailure> {
    let linked = match linked {
        Some(linked) if linked.access == asked.access => linked,
        _ => linked.insert(Linked {
            sandbox: Sandbox::open(module::read(module)?, &asked.access, home)?,
            access: asked.access.clone(),
        }),
    };
    linked.sandbox.ask(&asked.question)
}
