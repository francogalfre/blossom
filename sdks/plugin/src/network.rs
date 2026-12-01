use std::collections::BTreeMap;

use blossom_protocol::plugin::{NetworkPost, NetworkRequest, NetworkResponse, Refusal};

use crate::reply::asked;

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "fetch"]
    fn fetch_function(request: u64) -> u64;
}

pub fn get(url: &str, headers: BTreeMap<String, String>) -> Result<NetworkResponse, Refusal> {
    get_answering(url, headers, &[])
}

pub fn get_answering(
    url: &str,
    headers: BTreeMap<String, String>,
    names: &[&str],
) -> Result<NetworkResponse, Refusal> {
    let request = NetworkRequest {
        url: url.to_owned(),
        headers,
        answer_headers: names.iter().map(|name| (*name).to_owned()).collect(),
        post: None,
    };
    asked(fetch_function, request)
}

pub fn post(
    url: &str,
    headers: BTreeMap<String, String>,
    content_type: &str,
    body: &str,
) -> Result<NetworkResponse, Refusal> {
    let request = NetworkRequest {
        url: url.to_owned(),
        headers,
        answer_headers: Vec::new(),
        post: Some(NetworkPost {
            content_type: content_type.to_owned(),
            body: body.to_owned(),
        }),
    };
    asked(fetch_function, request)
}
