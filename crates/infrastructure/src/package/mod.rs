mod folder;
mod installer;
pub(crate) mod manifest;

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;

pub use installer::FolderPackages;
