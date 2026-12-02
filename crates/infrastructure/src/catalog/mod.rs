mod adapter;
mod address;
mod digest;
mod hexadecimal;
mod keys;
mod signature;
mod source;
mod translation;

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod network;
#[cfg(test)]
pub(crate) mod server;
#[cfg(test)]
mod tests;

use blossom_application::catalog::{Catalog, CatalogFailure};
use blossom_protocol::catalog::MAXIMUM_INDEX_SIZE;

pub(crate) use adapter::{is_program, is_target};
pub use digest::digest;
pub(crate) use digest::is_digest;
pub use hexadecimal::encoded;
pub use keys::{KEYS, LOWEST_SEQUENCE, MARKER};
pub use signature::is_configured;
pub use source::HttpsCatalog;
pub use translation::is_version;

pub fn read(index: &[u8], signature: &[u8], keys: &[&str]) -> Result<Catalog, CatalogFailure> {
    is_within_its_size(index)?;
    signature::verify(index, signature, keys)?;
    translation::read(index)
}

pub fn check(index: &[u8]) -> Result<Catalog, CatalogFailure> {
    is_within_its_size(index)?;
    translation::read(index)
}

fn is_within_its_size(index: &[u8]) -> Result<(), CatalogFailure> {
    match u64::try_from(index.len()).is_ok_and(|size| size <= MAXIMUM_INDEX_SIZE) {
        true => Ok(()),
        false => Err(CatalogFailure::TooLarge),
    }
}
