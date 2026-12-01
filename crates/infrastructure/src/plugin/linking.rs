use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use blossom_application::plugin::{Access, CredentialKind, PluginIdentifier};
use blossom_application::ports::CredentialStore;
use blossom_protocol::plugin::{
    FileContent, FolderContent, HostReply, Moment, NetworkRequest, NetworkResponse, Refusal,
    SettingValues,
};
use extism::convert::Json;
use extism::{CurrentPlugin, Error, Function, PTR, UserData, Val, ValType};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::Uri;

use super::credentialed::Credentialed;
use super::network::Network;
use super::surroundings::Surroundings;
use super::{files, network};

const FETCH_FUNCTION: &str = "fetch";
const READ_FUNCTION: &str = "read";
const LIST_FUNCTION: &str = "list";
const NOW_FUNCTION: &str = "now";
const SETTINGS_FUNCTION: &str = "settings";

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

pub(super) type CallTime = Arc<Mutex<Result<Moment, Refusal>>>;

type Visit<Request, Answer> = fn(&Request, &Access, Option<&Path>) -> Result<Answer, Refusal>;

pub(super) fn functions(
    access: &Access,
    surroundings: &Surroundings,
    call_time: &CallTime,
) -> [Function; 5] {
    let fetch = if access.hosts.is_empty() {
        refusing::<NetworkResponse>(FETCH_FUNCTION)
    } else {
        fetching(Fetching {
            hosts: access.hosts.clone(),
            sends: access.sends.clone(),
            network: Arc::clone(&surroundings.network),
            credentials: access.credentials.clone(),
            sends_with_credential: access.sends_with_credential.clone(),
            store: Arc::clone(&surroundings.credentials),
            plugin: surroundings.plugin.clone(),
        })
    };
    let reach = || Reach {
        access: access.clone(),
        home: surroundings.home.clone(),
    };
    let (read, list) = if access.paths.is_empty() && access.folders.is_empty() {
        (
            refusing::<FileContent>(READ_FUNCTION),
            refusing::<FolderContent>(LIST_FUNCTION),
        )
    } else {
        (
            visiting(READ_FUNCTION, reach(), files::read),
            visiting(LIST_FUNCTION, reach(), files::list),
        )
    };
    let values = SettingValues {
        values: access
            .settings
            .iter()
            .map(|(key, value)| (key.0.clone(), value.clone()))
            .collect(),
    };
    [
        fetch,
        read,
        list,
        telling(Arc::clone(call_time)),
        settling(values),
    ]
}

fn settling(values: SettingValues) -> Function {
    let no_inputs: [ValType; 0] = [];
    Function::new(
        SETTINGS_FUNCTION,
        no_inputs,
        [PTR],
        UserData::new(values),
        |plugin, _, outputs, values| {
            let values = values.get()?;
            let values = values
                .lock()
                .map_err(|_| Error::msg("the settings are gone"))?
                .clone();
            reply(plugin, outputs, &HostReply::Answered(values))
        },
    )
}

fn refusing<Answer: Serialize + 'static>(name: &str) -> Function {
    Function::new(
        name,
        [PTR],
        [PTR],
        UserData::new(()),
        |plugin, _, outputs, _| {
            reply(
                plugin,
                outputs,
                &HostReply::<Answer>::Refused(Refusal::NotGranted),
            )
        },
    )
}

fn fetching(fetching: Fetching) -> Function {
    Function::new(
        FETCH_FUNCTION,
        [PTR],
        [PTR],
        UserData::new(fetching),
        |plugin, inputs, outputs, fetching| {
            let Json(request): Json<NetworkRequest> = plugin.memory_get_val(&inputs[0])?;
            let fetching = fetching.get()?;
            let fetching = fetching
                .lock()
                .map_err(|_| Error::msg("the hosts are gone"))?;
            let time_left = plugin.time_remaining();
            let header = || credential(&request, &fetching);
            let credentialed = Credentialed {
                network: &*fetching.network,
                header: &header,
            };
            let fetched = network::fetch(
                &request,
                &fetching.hosts,
                &fetching.sends,
                time_left,
                &credentialed,
            );
            reply(plugin, outputs, &settled(fetched))
        },
    )
}

fn credential(request: &NetworkRequest, fetching: &Fetching) -> Option<(String, String)> {
    let uri: Uri = request.url.parse().ok()?;
    let host = uri.host()?.to_ascii_lowercase();
    let kind = fetching.credentials.get(&host)?;
    if request.post.is_some() && !fetching.sends_with_credential.contains(&host) {
        return None;
    }
    let secret = fetching.store.read(fetching.plugin.as_ref()?, &host)?;
    Some(kind.header(&secret))
}

fn telling(call_time: CallTime) -> Function {
    let no_inputs: [ValType; 0] = [];
    Function::new(
        NOW_FUNCTION,
        no_inputs,
        [PTR],
        UserData::new(call_time),
        |plugin, _, outputs, call_time| {
            let call_time = call_time.get()?;
            let call_time = call_time
                .lock()
                .map_err(|_| Error::msg("the time is gone"))?;
            let told = *call_time.lock().unwrap_or_else(PoisonError::into_inner);
            reply(plugin, outputs, &settled(told))
        },
    )
}

fn visiting<Request: DeserializeOwned + 'static, Answer: Serialize + 'static>(
    name: &str,
    reach: Reach,
    visit: Visit<Request, Answer>,
) -> Function {
    Function::new(
        name,
        [PTR],
        [PTR],
        UserData::new(reach),
        move |plugin, inputs, outputs, reach| {
            let Json(request): Json<Request> = plugin.memory_get_val(&inputs[0])?;
            let reach = reach.get()?;
            let reach = reach.lock().map_err(|_| Error::msg("the paths are gone"))?;
            let visited = visit(&request, &reach.access, reach.home.as_deref());
            reply(plugin, outputs, &settled(visited))
        },
    )
}

fn settled<Answer>(outcome: Result<Answer, Refusal>) -> HostReply<Answer> {
    match outcome {
        Ok(answer) => HostReply::Answered(answer),
        Err(refusal) => HostReply::Refused(refusal),
    }
}

fn reply<Answer: Serialize>(
    plugin: &mut CurrentPlugin,
    outputs: &mut [Val],
    reply: &HostReply<Answer>,
) -> Result<(), Error> {
    plugin.memory_set_val(&mut outputs[0], Json(reply))
}
