use std::fs;
use std::io::{BufRead, Write};
use std::path::Path;

use blossom_infrastructure::catalog::{check, encoded};
use blossom_protocol::catalog::CatalogIndex;
use ring::signature::{Ed25519KeyPair, KeyPair};

use crate::failure::said;
use crate::layout::Layout;
use crate::summary::summary;
use crate::verifying::{contents, verify};
use crate::{record, secrecy};

pub(crate) fn sign(
    layout: &Layout,
    key: &Path,
    keys: &[&str],
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<u64, Vec<String>> {
    let one = |problem: String| vec![problem];
    let pair = private_key(layout, key, keys).map_err(one)?;
    let index = fs::read(layout.index())
        .map_err(|error| one(format!("{}: {error}", layout.index().display())))?;
    let catalog = check(&index).map_err(|failure| {
        one(format!(
            "Blossom would refuse apps/catalog/public: {}",
            said(&failure)
        ))
    })?;
    let problems = contents(layout, &catalog);
    if !problems.is_empty() {
        return Err(problems);
    }
    let next: CatalogIndex =
        serde_json::from_slice(&index).map_err(|error| one(error.to_string()))?;
    let previous = record::previous(layout, keys).map_err(one)?;
    let signed = secrecy::signed(key);
    let last = match fs::read(&signed) {
        Ok(last) => Some(last),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(one(format!("{}: {error}", signed.display()))),
    };
    if last != fs::read(layout.published_index()).ok() {
        return Err(one(format!(
            "apps/catalog/published is not the last index signed with this key, kept in {}: the record of the repository was changed, or this key was moved without it",
            signed.display()
        )));
    }
    if let Some(previous) = &previous
        && next.sequence <= previous.sequence
    {
        return Err(one(format!(
            "its sequence is {}, and {} was already published: build the catalog again",
            next.sequence, previous.sequence
        )));
    }
    let failed = |error: std::io::Error| one(error.to_string());
    for line in summary(previous.as_ref(), &next) {
        writeln!(output, "{line}").map_err(failed)?;
    }
    write!(
        output,
        "Type {} to sign it, or anything else to stop: ",
        next.sequence
    )
    .map_err(failed)?;
    output.flush().map_err(failed)?;
    let mut typed = String::new();
    input.read_line(&mut typed).map_err(failed)?;
    if typed.trim() != next.sequence.to_string() {
        return Err(one("Nothing was signed.".to_owned()));
    }
    fs::write(layout.signature(), encoded(pair.sign(&index).as_ref())).map_err(failed)?;
    let sequence = verify(layout, keys).inspect_err(|_| {
        let _ = fs::remove_file(layout.signature());
    })?;
    let record = layout.published_index();
    if let Some(folder) = record.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    fs::copy(layout.index(), record).map_err(failed)?;
    fs::copy(layout.signature(), layout.published_signature()).map_err(failed)?;
    fs::write(&signed, &index).map_err(failed)?;
    writeln!(
        output,
        "Signed sequence {sequence}. Commit apps/catalog/published, then deploy apps/catalog/public."
    )
    .map_err(failed)?;
    Ok(sequence)
}

fn private_key(layout: &Layout, key: &Path, keys: &[&str]) -> Result<Ed25519KeyPair, String> {
    secrecy::is_kept_apart(key, &layout.repository())?;
    let document = fs::read(key).map_err(|error| format!("{}: {error}", key.display()))?;
    let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(&document)
        .map_err(|_| format!("{} is not a private Ed25519 key in PKCS#8", key.display()))?;
    let public = encoded(pair.public_key().as_ref());
    if !keys.contains(&public.as_str()) {
        return Err(format!(
            "the public half of this key, {public}, is not one Blossom trusts: Blossom would refuse what it signs"
        ));
    }
    Ok(pair)
}
