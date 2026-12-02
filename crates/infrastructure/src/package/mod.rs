#[cfg(test)]
pub(crate) mod fixture;
mod folders;
mod installer;
mod manifest;
#[cfg(test)]
mod tests;

pub use folders::PackageFolders;
pub use installer::FolderPackages;
pub use manifest::{MANIFEST, NamedFile, named_files, packaged};
