use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use blossom_application::plugin::{
    Access, AlarmChange, Changes, CredentialKind, PluginIdentifier, Situation, is_alarm_allowed,
};
use blossom_application::ports::CredentialStore;
use blossom_protocol::plugin::second::{self, Alarm, KeptText};
use blossom_protocol::plugin::{
    FileContent, FolderContent, HostReply, MAXIMUM_KEPT_LENGTH, Moment, NetworkRequest,
    NetworkResponse, Refusal, SettingValues,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::Uri;

use super::credentialed::Credentialed;
use super::function::HostFunction;
use super::network::Network;
use super::surroundings::Surroundings;
use super::{files, network};

pub(super) type CallTime = Arc<Mutex<Result<Moment, Refusal>>>;

type Visit<Request, Answer> = fn(&Request, &Access, Option<&Path>) -> Result<Answer, Refusal>;

pub(super) struct Capabilities {
    fetching: Option<Fetching>,
    reach: Option<Reach>,
    values: SettingValues,
    call_time: CallTime,
    call: Mutex<Call>,
}

#[derive(Default)]
struct Call {
    situation: Situation,
    changes: Changes,
}

struct Fetching {
    hosts: BTreeSet<String>,
    sends: BTreeSet<String>,
    network: Arc<dyn Network>,
    credentials: BTreeMap<String, CredentialKind>,
    sends_with_credential: BTreeSet<String>,
    store: Arc<dyn CredentialStore>,
    plugin: Option<PluginIdentifier>,
}

struct Reach {
    access: Access,
    home: Option<PathBuf>,
}

impl Capabilities {
    pub(super) fn new(access: &Access, surroundings: &Surroundings, call_time: &CallTime) -> Self {
        let fetching = (!access.hosts.is_empty()).then(|| Fetching {
            hosts: access.hosts.clone(),
            sends: access.sends.clone(),
            network: Arc::clone(&surroundings.network),
            credentials: access.credentials.clone(),
            sends_with_credential: access.sends_with_credential.clone(),
            store: Arc::clone(&surroundings.credentials),
            plugin: surroundings.plugin.clone(),
        });
        let reach = (!access.paths.is_empty() || !access.folders.is_empty()).then(|| Reach {
            access: access.clone(),
            home: surroundings.home.clone(),
        });
        let values = SettingValues {
            values: access
                .settings
                .iter()
                .map(|(key, value)| (key.0.clone(), value.clone()))
                .collect(),
        };
        Self {
            fetching,
            reach,
            values,
            call_time: Arc::clone(call_time),
            call: Mutex::default(),
        }
    }

    pub(super) fn begin(&self, situation: Situation) {
        *self.call.lock().unwrap_or_else(PoisonError::into_inner) = Call {
            situation,
            changes: Changes::default(),
        };
    }

    pub(super) fn end(&self) -> Changes {
        std::mem::take(
            &mut self
                .call
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .changes,
        )
    }

    pub(super) fn answer(
        &self,
        function: HostFunction,
        request: &[u8],
        time_left: Option<Duration>,
    ) -> Result<Vec<u8>, String> {
        match function {
            HostFunction::Fetch => match &self.fetching {
                Some(fetching) => {
                    let request: NetworkRequest = parsed(request)?;
                    encoded(&settled(fetching.fetch(&request, time_left)))
                }
                None => encoded(&HostReply::<NetworkResponse>::Refused(Refusal::NotGranted)),
            },
            HostFunction::Read => self.visit::<_, FileContent>(request, files::read),
            HostFunction::List => self.visit::<_, FolderContent>(request, files::list),
            HostFunction::Now => {
                let told = *self
                    .call_time
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                encoded(&settled(told))
            }
            HostFunction::Settings => encoded(&HostReply::Answered(self.values.clone())),
            HostFunction::Alarm => {
                let alarm: Alarm = parsed(request)?;
                encoded(&settled(self.alarm(alarm)))
            }
            HostFunction::Recall => encoded(&settled(self.recall())),
            HostFunction::Remember => {
                let kept: KeptText = parsed(request)?;
                encoded(&settled(self.remember(kept)))
            }
        }
    }

    fn alarm(&self, alarm: Alarm) -> Result<Alarm, Refusal> {
        let mut call = self.call.lock().unwrap_or_else(PoisonError::into_inner);
        if !call.situation.is_alerting || !speaks_the_second_version(&call.situation) {
            return Err(Refusal::NotGranted);
        }
        let change = match alarm.at {
            Some(at) => {
                let moment = self
                    .call_time
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .map_err(|_| Refusal::Failed)?;
                if !is_alarm_allowed(moment.seconds, at) {
                    return Err(Refusal::NotAllowed);
                }
                AlarmChange::Set(at)
            }
            None => AlarmChange::Cleared,
        };
        call.changes.alarm = Some(change);
        Ok(alarm)
    }

    fn recall(&self) -> Result<KeptText, Refusal> {
        let call = self.call.lock().unwrap_or_else(PoisonError::into_inner);
        if !speaks_the_second_version(&call.situation) {
            return Err(Refusal::NotGranted);
        }
        Ok(KeptText {
            text: call
                .changes
                .kept
                .clone()
                .unwrap_or_else(|| call.situation.kept.clone()),
        })
    }

    fn remember(&self, kept: KeptText) -> Result<KeptText, Refusal> {
        let mut call = self.call.lock().unwrap_or_else(PoisonError::into_inner);
        if !speaks_the_second_version(&call.situation) {
            return Err(Refusal::NotGranted);
        }
        if kept.text.len() > MAXIMUM_KEPT_LENGTH {
            return Err(Refusal::TooLarge);
        }
        call.changes.kept = Some(kept.text.clone());
        Ok(kept)
    }

    fn visit<Request: DeserializeOwned, Answer: Serialize>(
        &self,
        request: &[u8],
        visit: Visit<Request, Answer>,
    ) -> Result<Vec<u8>, String> {
        match &self.reach {
            Some(reach) => {
                let request: Request = parsed(request)?;
                encoded(&settled(visit(
                    &request,
                    &reach.access,
                    reach.home.as_deref(),
                )))
            }
            None => encoded(&HostReply::<Answer>::Refused(Refusal::NotGranted)),
        }
    }
}

impl Fetching {
    fn fetch(
        &self,
        request: &NetworkRequest,
        time_left: Option<Duration>,
    ) -> Result<NetworkResponse, Refusal> {
        let header = || self.credential(request);
        let credentialed = Credentialed {
            network: &*self.network,
            header: &header,
        };
        network::fetch(request, &self.hosts, &self.sends, time_left, &credentialed)
    }

    fn credential(&self, request: &NetworkRequest) -> Option<(String, String)> {
        let uri: Uri = request.url.parse().ok()?;
        let host = uri.host()?.to_ascii_lowercase();
        let kind = self.credentials.get(&host)?;
        if request.post.is_some() && !self.sends_with_credential.contains(&host) {
            return None;
        }
        let secret = self.store.read(self.plugin.as_ref()?, &host)?;
        Some(kind.header(&secret))
    }
}

fn speaks_the_second_version(situation: &Situation) -> bool {
    situation.contract_version >= second::CONTRACT_VERSION
}

fn parsed<Request: DeserializeOwned>(request: &[u8]) -> Result<Request, String> {
    serde_json::from_slice(request).map_err(|error| error.to_string())
}

fn encoded<Answer: Serialize>(reply: &HostReply<Answer>) -> Result<Vec<u8>, String> {
    serde_json::to_vec(reply).map_err(|error| error.to_string())
}

fn settled<Answer>(outcome: Result<Answer, Refusal>) -> HostReply<Answer> {
    match outcome {
        Ok(answer) => HostReply::Answered(answer),
        Err(refusal) => HostReply::Refused(refusal),
    }
}
