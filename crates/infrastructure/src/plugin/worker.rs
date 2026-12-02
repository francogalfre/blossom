use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Access, Answer, Changes, PluginFailure, PluginIdentifier, PluginReport, Question, Situation,
};
use blossom_application::ports::EventSink;

use super::file::PluginFile;
use super::module;
use super::sandbox::Sandbox;
use super::surroundings::Surroundings;

const WAITING_QUESTIONS: usize = 8;
const ABANDONED: &str = "the runtime gave up on the module";

pub(super) struct Worker {
    generation: u64,
    questions: SyncSender<Asked>,
    is_thrown_away: Arc<AtomicBool>,
}

struct Asked {
    question: Question,
    access: Access,
    situation: Situation,
    sink: EventSink,
}

struct Linked {
    access: Access,
    sandbox: Sandbox,
}

struct Serving {
    identifier: PluginIdentifier,
    generation: u64,
    file: PluginFile,
    surroundings: Surroundings,
    is_thrown_away: Arc<AtomicBool>,
}

impl Worker {
    pub(super) fn start(
        identifier: PluginIdentifier,
        generation: u64,
        file: PluginFile,
        surroundings: Surroundings,
    ) -> Self {
        let (questions, waiting) = mpsc::sync_channel(WAITING_QUESTIONS);
        let is_thrown_away = Arc::new(AtomicBool::new(false));
        let surroundings = Surroundings {
            plugin: Some(identifier.clone()),
            ..surroundings
        };
        let serving = Serving {
            identifier,
            generation,
            file,
            surroundings,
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

    pub(super) fn ask(
        &self,
        question: Question,
        access: Access,
        situation: Situation,
        sink: EventSink,
    ) -> Result<(), Question> {
        self.questions
            .try_send(Asked {
                question,
                access,
                situation,
                sink,
            })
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
    changes: Changes,
) -> Event {
    Event::PluginReported(PluginReport::Answered {
        identifier,
        generation,
        question,
        outcome,
        changes,
    })
}

impl Serving {
    fn serve(&self, waiting: &Receiver<Asked>) {
        let mut linked = None;
        let mut kept: Option<String> = None;
        for asked in waiting {
            if self.is_thrown_away.load(Ordering::Relaxed) {
                return;
            }
            let situation = Situation {
                kept: kept.clone().unwrap_or_else(|| asked.situation.kept.clone()),
                ..asked.situation.clone()
            };
            let attempt = panic::catch_unwind(AssertUnwindSafe(|| {
                answer(
                    &mut linked,
                    &self.file,
                    &self.surroundings,
                    &asked,
                    situation,
                )
            }));
            let (outcome, changes) = attempt.unwrap_or_else(|_| {
                (
                    Err(PluginFailure::Unreadable(ABANDONED.to_owned())),
                    Changes::default(),
                )
            });
            if outcome.is_err() {
                linked = None;
                kept = None;
            } else if let Some(text) = &changes.kept {
                kept = Some(text.clone());
            }
            let report = answered(
                self.identifier.clone(),
                self.generation,
                asked.question,
                outcome,
                changes,
            );
            let _ = panic::catch_unwind(AssertUnwindSafe(|| (asked.sink)(vec![report])));
        }
    }
}

fn answer(
    linked: &mut Option<Linked>,
    file: &PluginFile,
    surroundings: &Surroundings,
    asked: &Asked,
    situation: Situation,
) -> (Result<Answer, PluginFailure>, Changes) {
    let linked = match linked {
        Some(linked) if linked.access == asked.access => linked,
        _ => {
            let opened = module::read(&file.path)
                .and_then(|source| Sandbox::open(file.kind, source, &asked.access, surroundings));
            match opened {
                Ok(sandbox) => linked.insert(Linked {
                    sandbox,
                    access: asked.access.clone(),
                }),
                Err(failure) => return (Err(failure), Changes::default()),
            }
        }
    };
    linked.sandbox.ask(&asked.question, situation)
}
