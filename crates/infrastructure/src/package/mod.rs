mod folder;
mod installer;
pub(crate) mod manifest;

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;

pub use folder::packaged;
pub use installer::FolderPackages;
pub use manifest::{MANIFEST, NamedFile, named_files};
