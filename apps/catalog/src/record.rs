use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use blossom_infrastructure::catalog::read;
use blossom_protocol::catalog::{CatalogIndex, Revocation};

use crate::failure::said;
use crate::layout::Layout;

pub(crate) fn previous(layout: &Layout, keys: &[&str]) -> Result<Option<CatalogIndex>, String> {
    let index = optional(&layout.published_index())?;
    let signature = optional(&layout.published_signature())?;
    let (index, signature) = match (index, signature) {
        (None, None) => return Ok(None),
        (Some(index), Some(signature)) => (index, signature),
        _ => {
            return Err(
                "apps/catalog/published holds an index without its signature, or the reverse"
                    .to_owned(),
            );
        }
    };
    read(&index, &signature, keys).map_err(|failure| {
        format!(
            "the last published index, in apps/catalog/published, is refused: {}",
            said(&failure)
        )
    })?;
    serde_json::from_slice(&index)
        .map(Some)
        .map_err(|error| error.to_string())
}

pub(crate) fn continues(
    previous: Option<CatalogIndex>,
    lowest_sequence: u64,
) -> Result<Option<CatalogIndex>, String> {
    let sequence = previous.as_ref().map_or(0, |previous| previous.sequence);
    match sequence < lowest_sequence {
        true => Err(format!(
            "the catalog published is at sequence {sequence}, and Blossom accepts nothing below {lowest_sequence}: fetch the catalog that is published into apps/catalog/published before building"
        )),
        false => Ok(previous),
    }
}

pub(crate) fn revoked(layout: &Layout) -> Result<Vec<Revocation>, String> {
    let text = fs::read(layout.revoked()).map_err(|error| format!("revoked.json: {error}"))?;
    serde_json::from_slice(&text).map_err(|error| format!("revoked.json: {error}"))
}

fn optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}
