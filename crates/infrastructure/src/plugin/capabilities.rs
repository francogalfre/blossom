use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use blossom_application::plugin::{Access, CredentialKind, PluginIdentifier};
use blossom_application::ports::CredentialStore;
use blossom_protocol::plugin::{
    FileContent, FolderContent, HostReply, Moment, NetworkRequest, NetworkResponse, Refusal,
    SettingValues,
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
        }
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
        }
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
