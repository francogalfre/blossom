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
    read_request(requested(path, None))
}

pub fn read_window(path: &str, from: u64) -> Result<String, Refusal> {
    read_request(requested(path, Some(from)))
}

pub fn entries(path: &str) -> Result<Vec<FolderEntry>, Refusal> {
    settled(unsafe { list(Json(requested(path, None))) }).map(|content| content.entries)
}

fn read_request(request: FileRequest) -> Result<String, Refusal> {
    settled(unsafe { read(Json(request)) }).map(|content| content.text)
}

fn requested(path: &str, from: Option<u64>) -> FileRequest {
    FileRequest {
        path: path.to_owned(),
        from,
    }
}
