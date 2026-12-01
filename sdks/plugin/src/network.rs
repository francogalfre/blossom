use std::collections::BTreeMap;

use blossom_protocol::plugin::{HostReply, NetworkRequest, NetworkResponse, Refusal};
use extism_pdk::{Json, host_fn};

use crate::reply::settled;

#[host_fn]
extern "ExtismHost" {
    fn fetch(request: Json<NetworkRequest>) -> Json<HostReply<NetworkResponse>>;
}

pub fn get(url: &str, headers: BTreeMap<String, String>) -> Result<NetworkResponse, Refusal> {
    let request = NetworkRequest {
        url: url.to_owned(),
        headers,
    };
    settled(unsafe { fetch(Json(request)) })
}
