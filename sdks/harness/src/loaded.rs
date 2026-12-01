use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Access, Answer, PluginDescription, PluginFailure, PluginIdentifier, PluginReport, PluginTask,
    Question, Secret,
};
use blossom_application::ports::{CredentialStore, EventSink, PluginHost};
use blossom_infrastructure::plugin::{CredentialMemory, ExtismPluginHost, Network};
use blossom_protocol::plugin::Moment;

use crate::module::built;
use crate::recorded::Recorded;
use crate::stopped::StoppedClock;
use crate::temporary::TemporaryFolder;

const IDENTIFIER: &str = "plugin";
const GENERATION: u64 = 1;
const PATIENCE: Duration = Duration::from_secs(60);
const STOPPED_AT: Moment = Moment {
    seconds: 0,
    offset_seconds: 0,
};

static MODULES: Mutex<BTreeMap<String, Vec<u8>>> = Mutex::new(BTreeMap::new());
static DESCRIBING: Mutex<()> = Mutex::new(());

pub struct LoadedPlugin {
    host: ExtismPluginHost,
    reports: Receiver<PluginReport>,
    description: PluginDescription,
    clock: Arc<StoppedClock>,
    credentials: Arc<CredentialMemory>,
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
        fs::write(plugins.join(format!("{IDENTIFIER}.wasm")), module(package))
            .expect("the module could not be written");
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

    pub fn ask(&self, question: Question, access: &Access) -> Result<Answer, PluginFailure> {
        self.host.perform(PluginTask::Ask {
            identifier: PluginIdentifier(IDENTIFIER.to_owned()),
            generation: GENERATION,
            question,
            access: access.clone(),
        });
        loop {
            if let PluginReport::Answered { outcome, .. } = next(&self.reports) {
                return outcome;
            }
        }
    }
}

pub(crate) fn module(package: &str) -> Vec<u8> {
    let mut modules = MODULES.lock().unwrap_or_else(PoisonError::into_inner);
    modules
        .entry(package.to_owned())
        .or_insert_with(|| built(package))
        .clone()
}

fn next(reports: &Receiver<PluginReport>) -> PluginReport {
    reports
        .recv_timeout(PATIENCE)
        .expect("the host reported nothing")
}
