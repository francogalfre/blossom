mod name;
mod refusal;
mod refused;

pub use name::FolderName;
pub use refusal::FolderRefusal;
pub use refused::RefusedFolder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub name: FolderName,
    pub title: String,
}
