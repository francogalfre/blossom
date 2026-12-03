use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Access, AlarmChange, Answer, PluginDescription, PluginFailure, PluginIdentifier, PluginKind,
    PluginRecord, PluginReport, PluginTask, Question, Secret, Situation,
};
use blossom_application::ports::{CredentialStore, EventSink, PluginHost};
use blossom_infrastructure::plugin::{CredentialMemory, ExtismPluginHost, Network, extension};
use blossom_protocol::plugin::Moment;

use crate::module::built;
use crate::recorded::Recorded;
use crate::stopped::StoppedClock;
use crate::temporary::TemporaryFolder;

const IDENTIFIER: &str = "plugin";
const FIRST_GENERATION: u64 = 1;
const PATIENCE: Duration = Duration::from_secs(60);
const STOPPED_AT: Moment = Moment {
    seconds: 0,
    offset_seconds: 0,
};

static MODULES: Mutex<BTreeMap<String, (Vec<u8>, PluginKind)>> = Mutex::new(BTreeMap::new());
static DESCRIBING: Mutex<()> = Mutex::new(());

pub struct LoadedPlugin {
    host: ExtismPluginHost,
    reports: Receiver<PluginReport>,
    description: PluginDescription,
    clock: Arc<StoppedClock>,
    credentials: Arc<CredentialMemory>,
    record: Mutex<PluginRecord>,
    is_alerting: Mutex<bool>,
    generation: Mutex<u64>,
    _folder: TemporaryFolder,
}

impl LoadedPlugin {
    pub fn start(package: &str, home: &Path, network: Arc<Recorded>) -> Self {
        Self::reaching(package, home, network)
    }

    pub(crate) fn reaching(package: &str, home: &Path, network: Arc<dyn Network>) -> Self {
        let folder = TemporaryFolder::new(package);
        let plugins = folder.path().join("plugins");
        fs::create_dir(&plugins).expect("the folder of plugins could not be made");
        let (module, kind) = loaded(package);
        let file = plugins.join(IDENTIFIER).with_extension(extension(kind));
        fs::write(file, module).expect("the module could not be written");
        let (sender, reports) = mpsc::channel();
        let sink: EventSink = Arc::new(move |events| {
            for event in events {
                if let Event::PluginReported(report) = event {
                    let _ = sender.send(report);
                }
            }
        });
        let clock = Arc::new(StoppedClock::at(STOPPED_AT));
        let credentials = Arc::new(CredentialMemory::default());
        let host = ExtismPluginHost::reaching(
            plugins,
            Some(home.to_path_buf()),
            network,
            Arc::clone(&clock) as Arc<_>,
            Arc::clone(&credentials) as Arc<_>,
        );
        let describing = DESCRIBING.lock().unwrap_or_else(PoisonError::into_inner);
        host.start(sink);
        let description = loop {
            match next(&reports) {
                PluginReport::Described {
                    outcome: Ok(description),
                    ..
                } => break description,
                PluginReport::Described {
                    outcome: Err(failure),
                    ..
                } => panic!("{package} could not be described: {failure:?}"),
                _ => {}
            }
        };
        drop(describing);
        Self {
            host,
            reports,
            description,
            clock,
            credentials,
            record: Mutex::default(),
            is_alerting: Mutex::new(false),
            generation: Mutex::new(FIRST_GENERATION),
            _folder: folder,
        }
    }

    pub fn description(&self) -> &PluginDescription {
        &self.description
    }

    pub fn keep_credential(&self, host: &str, secret: &str) {
        let secret = Secret::new(secret.to_owned()).expect("the secret is not one plain word");
        self.credentials
            .write(&PluginIdentifier(IDENTIFIER.to_owned()), host, &secret);
    }

    pub fn set_time(&self, moment: Moment) {
        self.clock.set(moment);
    }

    pub fn allow_alerts(&self, is_alerting: bool) {
        *lock(&self.is_alerting) = is_alerting;
    }

    pub fn keep(&self, text: &str) {
        *lock(&self.generation) += 1;
        *lock(&self.record) = PluginRecord {
            alarm: None,
            kept: text.to_owned(),
        };
    }

    pub fn kept(&self) -> String {
        lock(&self.record).kept.clone()
    }

    pub fn alarm(&self) -> Option<u64> {
        lock(&self.record).alarm
    }

    pub fn ask(&self, question: Question, access: &Access) -> Result<Answer, PluginFailure> {
        self.host.perform(PluginTask::Ask {
            identifier: PluginIdentifier(IDENTIFIER.to_owned()),
            generation: *lock(&self.generation),
            question,
            access: access.clone(),
            situation: Situation {
                contract_version: self.description.contract_version,
                is_alerting: *lock(&self.is_alerting),
                kept: self.kept(),
                links: self.description.opens(access),
            },
        });
        loop {
            if let PluginReport::Answered {
                outcome, changes, ..
            } = next(&self.reports)
            {
                if outcome.is_ok() {
                    let mut record = lock(&self.record);
                    match changes.alarm {
                        Some(AlarmChange::Set(at)) => record.alarm = Some(at),
                        Some(AlarmChange::Cleared) => record.alarm = None,
                        None => {}
                    }
                    if let Some(kept) = changes.kept {
                        record.kept = kept;
                    }
                }
                return outcome;
            }
        }
    }
}

pub fn module(package: &str) -> Vec<u8> {
    loaded(package).0
}

pub fn kind(package: &str) -> PluginKind {
    loaded(package).1
}

fn loaded(package: &str) -> (Vec<u8>, PluginKind) {
    let mut modules = MODULES.lock().unwrap_or_else(PoisonError::into_inner);
    modules
        .entry(package.to_owned())
        .or_insert_with(|| built(package))
        .clone()
}

fn lock<Locked>(mutex: &Mutex<Locked>) -> std::sync::MutexGuard<'_, Locked> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn next(reports: &Receiver<PluginReport>) -> PluginReport {
    reports
        .recv_timeout(PATIENCE)
        .expect("the host reported nothing")
}
