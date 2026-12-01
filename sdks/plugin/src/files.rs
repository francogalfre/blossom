use blossom_protocol::plugin::{FileContent, FileRequest, HostReply, Refusal};
use extism_pdk::{Json, host_fn};

use crate::reply::settled;

#[host_fn]
extern "ExtismHost" {
    fn read(request: Json<FileRequest>) -> Json<HostReply<FileContent>>;
}

pub fn read_text(path: &str) -> Result<String, Refusal> {
    let request = FileRequest {
        path: path.to_owned(),
    };
    settled(unsafe { read(Json(request)) }).map(|content| content.text)
}
