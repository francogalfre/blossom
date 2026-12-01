use std::collections::BTreeMap;

use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};

use crate::reply::asked;

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "fetch"]
    fn fetch_function(request: u64) -> u64;
}

pub fn get(url: &str, headers: BTreeMap<String, String>) -> Result<NetworkResponse, Refusal> {
    let request = NetworkRequest {
        url: url.to_owned(),
        headers,
    };
    asked(fetch_function, request)
}
