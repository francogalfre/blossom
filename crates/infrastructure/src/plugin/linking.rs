use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use blossom_application::plugin::Access;
use blossom_protocol::plugin::{
    FileContent, FileRequest, HostReply, NetworkRequest, NetworkResponse, Refusal,
};
use extism::convert::Json;
use extism::{CurrentPlugin, Error, Function, PTR, UserData, Val};
use serde::Serialize;

use super::{files, network};

const FETCH_FUNCTION: &str = "fetch";
const READ_FUNCTION: &str = "read";

struct Reach {
    paths: BTreeSet<String>,
    home: Option<PathBuf>,
}

pub(super) fn functions(access: &Access, home: Option<&Path>) -> [Function; 2] {
    let fetch = if access.hosts.is_empty() {
        refusing::<NetworkResponse>(FETCH_FUNCTION)
    } else {
        fetching(access.hosts.clone())
    };
    let read = if access.paths.is_empty() {
        refusing::<FileContent>(READ_FUNCTION)
    } else {
        reading(Reach {
            paths: access.paths.clone(),
            home: home.map(Path::to_path_buf),
        })
    };
    [fetch, read]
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

fn fetching(hosts: BTreeSet<String>) -> Function {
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
            let fetched = network::get(&request, &hosts, time_left);
            reply(plugin, outputs, &settled(fetched))
        },
    )
}

fn reading(reach: Reach) -> Function {
    Function::new(
        READ_FUNCTION,
        [PTR],
        [PTR],
        UserData::new(reach),
        |plugin, inputs, outputs, reach| {
            let Json(request): Json<FileRequest> = plugin.memory_get_val(&inputs[0])?;
            let reach = reach.get()?;
            let reach = reach.lock().map_err(|_| Error::msg("the paths are gone"))?;
            let read = files::read(&request, &reach.paths, reach.home.as_deref());
            reply(plugin, outputs, &settled(read))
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
