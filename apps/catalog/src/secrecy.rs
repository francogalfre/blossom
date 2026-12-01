use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use blossom_infrastructure::catalog::encoded;
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};

const OWNER_ONLY: u32 = 0o600;
const SIGNED_EXTENSION: &str = "signed";
const OTHERS: u32 = 0o077;

pub(crate) fn generate(key: &Path, repository: &Path) -> Result<String, String> {
    if is_inside(&absolute(key)?, repository) {
        return Err(
            "the private key must live outside the repository, where no commit can take it"
                .to_owned(),
        );
    }
    let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
        .map_err(|_| "a key could not be made".to_owned())?;
    let pair = Ed25519KeyPair::from_pkcs8(document.as_ref())
        .map_err(|_| "the key made could not be read".to_owned())?;
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(OWNER_ONLY)
        .open(key)
        .map_err(|error| format!("{}: {error}", key.display()))?;
    file.write_all(document.as_ref())
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("{}: {error}", key.display()))?;
    Ok(encoded(pair.public_key().as_ref()))
}

pub(crate) fn signed(key: &Path) -> PathBuf {
    key.with_extension(SIGNED_EXTENSION)
}

pub(crate) fn is_kept_apart(key: &Path, repository: &Path) -> Result<(), String> {
    let key = key
        .canonicalize()
        .map_err(|error| format!("{}: {error}", key.display()))?;
    if is_inside(&key, repository) {
        return Err(
            "the private key is inside the repository: move it out before anything else".to_owned(),
        );
    }
    let mode = fs::metadata(&key)
        .map_err(|error| format!("{}: {error}", key.display()))?
        .permissions()
        .mode();
    if mode & OTHERS != 0 {
        return Err(format!(
            "{} can be read by other users: chmod 600 it",
            key.display()
        ));
    }
    Ok(())
}

fn is_inside(path: &Path, repository: &Path) -> bool {
    let repository = repository
        .canonicalize()
        .unwrap_or_else(|_| repository.to_path_buf());
    path.starts_with(repository)
}

fn absolute(key: &Path) -> Result<PathBuf, String> {
    let folder = key
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|error| format!("{}: {error}", key.display()))?;
    Ok(folder.join(key.file_name().unwrap_or_default()))
}
