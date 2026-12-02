use std::fs;

use blossom_infrastructure::catalog::read;
use blossom_protocol::catalog::{CatalogIndex, MAXIMUM_INDEX_SIZE, Revocation, SIGNATURE_LENGTH};

use crate::failure::said;
use crate::layout::{INDEX, Layout, SIGNATURE};
use crate::site::Site;

#[derive(Debug)]
pub(crate) struct Published {
    pub(crate) index: CatalogIndex,
    pub(crate) bytes: Vec<u8>,
}

pub(crate) fn previous(site: &Site, keys: &[&str]) -> Result<Option<Published>, String> {
    let unread = |problem: String| {
        format!(
            "the catalog published at {site} could not be read, so nothing was checked against it: {problem}"
        )
    };
    let index = site.fetch(INDEX, MAXIMUM_INDEX_SIZE).map_err(unread)?;
    let signature = site
        .fetch(
            SIGNATURE,
            u64::try_from(SIGNATURE_LENGTH).unwrap_or(u64::MAX),
        )
        .map_err(unread)?;
    let (bytes, signature) = match (index, signature) {
        (None, None) => return Ok(None),
        (Some(index), Some(signature)) => (index, signature),
        _ => {
            return Err(format!(
                "{site} serves an index without its signature, or the reverse"
            ));
        }
    };
    read(&bytes, &signature, keys).map_err(|failure| {
        format!(
            "the index published at {site} is refused: {}",
            said(&failure)
        )
    })?;
    let index = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    Ok(Some(Published { index, bytes }))
}

pub(crate) fn continues(
    previous: Option<Published>,
    lowest_sequence: u64,
) -> Result<Option<Published>, String> {
    let sequence = previous
        .as_ref()
        .map_or(0, |previous| previous.index.sequence);
    match sequence < lowest_sequence {
        true => Err(format!(
            "the catalog published is at sequence {sequence}, and Blossom accepts nothing below {lowest_sequence}: a catalog is never started over"
        )),
        false => Ok(previous),
    }
}

pub(crate) fn revoked(layout: &Layout) -> Result<Vec<Revocation>, String> {
    let text = fs::read(layout.revoked()).map_err(|error| format!("revoked.json: {error}"))?;
    serde_json::from_slice(&text).map_err(|error| format!("revoked.json: {error}"))
}
