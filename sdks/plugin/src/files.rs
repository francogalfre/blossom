use blossom_protocol::plugin::{
    FileContent, FileRequest, FolderContent, FolderEntry, HostReply, Refusal,
};
use extism_pdk::{Json, host_fn};

use crate::reply::settled;

#[host_fn]
extern "ExtismHost" {
    fn read(request: Json<FileRequest>) -> Json<HostReply<FileContent>>;
    fn list(request: Json<FileRequest>) -> Json<HostReply<FolderContent>>;
}

pub fn read_text(path: &str) -> Result<String, Refusal> {
    settled(unsafe { read(Json(requested(path))) }).map(|content| content.text)
}

pub fn entries(path: &str) -> Result<Vec<FolderEntry>, Refusal> {
    settled(unsafe { list(Json(requested(path))) }).map(|content| content.entries)
}

fn requested(path: &str) -> FileRequest {
    FileRequest {
        path: path.to_owned(),
    }
}
