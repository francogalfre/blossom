use blossom_protocol::plugin::{
    FileContent, FileRequest, FolderContent, FolderEntry, FolderRequest, Refusal,
};

use crate::reply::asked;

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "read"]
    fn read_function(request: u64) -> u64;
    #[link_name = "list"]
    fn list_function(request: u64) -> u64;
}

pub fn read_text(path: &str) -> Result<String, Refusal> {
    read_request(requested(path, None))
}

pub fn read_window(path: &str, from: u64) -> Result<String, Refusal> {
    read_request(requested(path, Some(from)))
}

pub fn entries(path: &str) -> Result<Vec<FolderEntry>, Refusal> {
    asked::<_, FolderContent>(
        list_function,
        FolderRequest {
            path: path.to_owned(),
        },
    )
    .map(|content| content.entries)
}

fn read_request(request: FileRequest) -> Result<String, Refusal> {
    asked::<_, FileContent>(read_function, request).map(|content| content.text)
}

fn requested(path: &str, from: Option<u64>) -> FileRequest {
    FileRequest {
        path: path.to_owned(),
        from,
    }
}
