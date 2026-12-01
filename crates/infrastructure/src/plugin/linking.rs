use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_application::plugin::Access;
use blossom_protocol::plugin::{
    FileContent, FileRequest, FolderContent, HostReply, NetworkRequest, NetworkResponse, Refusal,
};
use extism::convert::Json;
use extism::{CurrentPlugin, Error, Function, PTR, UserData, Val};
use serde::Serialize;

use super::network::Network;
use super::surroundings::Surroundings;
use super::{files, network};

const FETCH_FUNCTION: &str = "fetch";
const READ_FUNCTION: &str = "read";
const LIST_FUNCTION: &str = "list";

struct Hosts {
    hosts: BTreeSet<String>,
    network: Arc<dyn Network>,
}

struct Reach {
    paths: BTreeSet<String>,
    home: Option<PathBuf>,
}

type Visit<Answer> = fn(&FileRequest, &BTreeSet<String>, Option<&Path>) -> Result<Answer, Refusal>;

pub(super) fn functions(access: &Access, surroundings: &Surroundings) -> [Function; 3] {
    let fetch = if access.hosts.is_empty() {
        refusing::<NetworkResponse>(FETCH_FUNCTION)
    } else {
        fetching(Hosts {
            hosts: access.hosts.clone(),
            network: Arc::clone(&surroundings.network),
        })
    };
    let reach = || Reach {
        paths: access.paths.clone(),
        home: surroundings.home.clone(),
    };
    let (read, list) = if access.paths.is_empty() {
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
    [fetch, read, list]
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

fn fetching(hosts: Hosts) -> Function {
    Function::new(
        FETCH_FUNCTION,
        [PTR],
        [PTR],
        UserData::new(hosts),
        |plugin, inputs, outputs, hosts| {
            let Json(request): Json<NetworkRequest> = plugin.memory_get_val(&inputs[0])?;
            let hosts = hosts.get()?;
            let hosts = hosts.lock().map_err(|_| Error::msg("the hosts are gone"))?;
            let time_left = plugin.time_remaining();
            let fetched = network::get(&request, &hosts.hosts, time_left, &*hosts.network);
            reply(plugin, outputs, &settled(fetched))
        },
    )
}

fn visiting<Answer: Serialize + 'static>(
    name: &str,
    reach: Reach,
    visit: Visit<Answer>,
) -> Function {
    Function::new(
        name,
        [PTR],
        [PTR],
        UserData::new(reach),
        move |plugin, inputs, outputs, reach| {
            let Json(request): Json<FileRequest> = plugin.memory_get_val(&inputs[0])?;
            let reach = reach.get()?;
            let reach = reach.lock().map_err(|_| Error::msg("the paths are gone"))?;
            let visited = visit(&request, &reach.paths, reach.home.as_deref());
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
