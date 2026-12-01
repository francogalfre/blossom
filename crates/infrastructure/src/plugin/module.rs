use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use blossom_application::plugin::PluginFailure;

use super::text::flattened;

const MAXIMUM_MODULE_SIZE: u64 = 32 * 1024 * 1024;
const MAXIMUM_DETAIL_LENGTH: usize = 256;

pub(super) fn read(module: &Path) -> Result<Vec<u8>, PluginFailure> {
    let unreadable = |error: std::io::Error| {
        PluginFailure::Unreadable(flattened(&error.to_string(), MAXIMUM_DETAIL_LENGTH))
    };

    let metadata = fs::metadata(module).map_err(unreadable)?;
    if !metadata.is_file() {
        return Err(PluginFailure::Unreadable("it is not a file".to_owned()));
    }
    if metadata.len() > MAXIMUM_MODULE_SIZE {
        return Err(PluginFailure::TooLarge);
    }
    let mut bytes = Vec::new();
    File::open(module)
        .map_err(unreadable)?
        .take(MAXIMUM_MODULE_SIZE + 1)
        .read_to_end(&mut bytes)
        .map_err(unreadable)?;
    if bytes.len() as u64 > MAXIMUM_MODULE_SIZE {
        return Err(PluginFailure::TooLarge);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::plugin::fixture::TemporaryFolder;

    #[test]
    fn a_file_is_read_whole() {
        let folder = TemporaryFolder::new("module-whole");
        let module = folder.path().join("tally.wasm");
        fs::write(&module, b"\0asm").unwrap();

        assert_eq!(read(&module), Ok(b"\0asm".to_vec()));
    }

    #[test]
    fn a_file_past_the_largest_module_is_refused_without_being_kept() {
        let folder = TemporaryFolder::new("module-large");
        let module = folder.path().join("large.wasm");
        let file = File::create(&module).unwrap();
        file.set_len(MAXIMUM_MODULE_SIZE + 1).unwrap();

        assert_eq!(read(&module), Err(PluginFailure::TooLarge));
    }

    #[cfg(unix)]
    #[test]
    fn a_pipe_is_refused_without_waiting_for_someone_to_write_to_it() {
        let folder = TemporaryFolder::new("module-pipe");
        let pipe = folder.path().join("pipe.wasm");
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap();
        assert!(made.success());

        assert!(matches!(read(&pipe), Err(PluginFailure::Unreadable(_))));
    }

    #[test]
    fn what_is_not_a_file_is_unreadable() {
        let folder = TemporaryFolder::new("module-missing");

        for module in [
            folder.path().join("missing.wasm"),
            folder.path().to_path_buf(),
        ] {
            assert!(matches!(read(&module), Err(PluginFailure::Unreadable(_))));
        }
    }
}
