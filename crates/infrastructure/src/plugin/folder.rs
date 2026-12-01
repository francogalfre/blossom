use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use blossom_application::plugin::{PluginIdentifier, PluginKind};

use super::file::{KINDS, MODULE_EXTENSION, PluginFile, SCRIPT_EXTENSION, extension};
use super::naming::is_identifier;

const MAXIMUM_PLUGIN_COUNT: usize = 64;
const TEMPORARY_EXTENSION: &str = "temporary";

#[derive(Clone)]
pub(super) struct PluginFolder {
    path: PathBuf,
}

impl PluginFolder {
    pub(super) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub(super) fn list(&self) -> io::Result<Vec<PluginIdentifier>> {
        let entries = match fs::read_dir(&self.path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut identifiers = Vec::new();
        for entry in entries.flatten() {
            let file = PathBuf::from(entry.file_name());
            let is_a_plugin = entry.file_type().is_ok_and(|kind| kind.is_file())
                && file
                    .extension()
                    .is_some_and(|it| it == MODULE_EXTENSION || it == SCRIPT_EXTENSION);
            let name = file.file_stem().and_then(|stem| stem.to_str());
            if let Some(name) = name.filter(|name| is_a_plugin && is_identifier(name)) {
                identifiers.push(PluginIdentifier(name.to_owned()));
            }
        }
        identifiers.sort();
        identifiers.dedup();
        identifiers.truncate(MAXIMUM_PLUGIN_COUNT);
        Ok(identifiers)
    }

    pub(super) fn plugin(&self, identifier: &PluginIdentifier) -> Option<PluginFile> {
        let files: Vec<PluginFile> = KINDS
            .into_iter()
            .filter_map(|kind| {
                self.path(identifier, kind)
                    .map(|path| PluginFile { path, kind })
            })
            .collect();
        let first = files.first()?.clone();
        Some(
            files
                .into_iter()
                .find(|file| file.path.is_file())
                .unwrap_or(first),
        )
    }

    pub(super) fn store(
        &self,
        identifier: &PluginIdentifier,
        kind: PluginKind,
        plugin: &[u8],
    ) -> io::Result<()> {
        let destination = self
            .path(identifier, kind)
            .ok_or_else(|| io::Error::other("the plugin has no usable name"))?;
        fs::create_dir_all(&self.path)?;
        let temporary = destination.with_extension(TEMPORARY_EXTENSION);
        match fs::remove_file(&temporary) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let stored = self
            .write(&temporary, plugin)
            .and_then(|()| self.remove_other_files_of(identifier, kind))
            .and_then(|()| fs::rename(&temporary, destination));
        if stored.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        stored
    }

    pub(super) fn remove(&self, identifier: &PluginIdentifier) {
        for kind in KINDS {
            if let Some(file) = self.path(identifier, kind) {
                let _ = fs::remove_file(file);
            }
        }
    }

    fn path(&self, identifier: &PluginIdentifier, kind: PluginKind) -> Option<PathBuf> {
        is_identifier(&identifier.0).then(|| {
            self.path
                .join(&identifier.0)
                .with_extension(extension(kind))
        })
    }

    fn write(&self, temporary: &Path, plugin: &[u8]) -> io::Result<()> {
        let mut file = File::options()
            .write(true)
            .create_new(true)
            .open(temporary)?;
        file.write_all(plugin)?;
        file.sync_all()
    }

    fn remove_other_files_of(
        &self,
        identifier: &PluginIdentifier,
        kind: PluginKind,
    ) -> io::Result<()> {
        let wanted = format!("{}.{}", identifier.0, extension(kind));
        let names: Vec<String> = KINDS
            .into_iter()
            .map(|other| format!("{}.{}", identifier.0, extension(other)))
            .collect();
        for entry in fs::read_dir(&self.path)? {
            let name = entry?.file_name();
            let is_another_file = name
                .to_str()
                .is_some_and(|name| name != wanted && names.contains(&name.to_lowercase()));
            if is_another_file {
                fs::remove_file(self.path.join(name))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::fixture::TemporaryFolder;
    use blossom_application::plugin::PluginKind;

    #[test]
    fn a_folder_that_does_not_exist_holds_no_plugins() {
        let temporary = TemporaryFolder::new("folder-missing");
        let folder = PluginFolder::new(temporary.path().join("plugins"));

        assert_eq!(folder.list().unwrap(), []);
    }

    #[test]
    fn only_module_files_with_a_usable_name_are_plugins() {
        let temporary = TemporaryFolder::new("folder-list");
        let folder = PluginFolder::new(temporary.path().to_path_buf());
        for file in [
            "weather.wasm",
            "tally.wasm",
            "Tally.wasm.backup",
            "notes.txt",
            "Loud Name.wasm",
            ".hidden.wasm",
            "tally.temporary",
        ] {
            fs::write(temporary.path().join(file), b"module").unwrap();
        }
        fs::create_dir(temporary.path().join("folder.wasm")).unwrap();

        assert_eq!(folder.list().unwrap(), [named("tally"), named("weather")]);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_folder_is_not_a_plugin() {
        let temporary = TemporaryFolder::new("folder-link");
        let folder = PluginFolder::new(temporary.path().join("plugins"));
        let outside = temporary.path().join("outside.wasm");
        fs::write(&outside, b"module").unwrap();
        fs::create_dir(temporary.path().join("plugins")).unwrap();
        std::os::unix::fs::symlink(&outside, temporary.path().join("plugins/linked.wasm")).unwrap();

        assert_eq!(folder.list().unwrap(), []);
    }

    #[test]
    fn a_stored_module_is_listed_and_a_removed_one_is_gone() {
        let temporary = TemporaryFolder::new("folder-store");
        let folder = PluginFolder::new(temporary.path().join("nested").join("plugins"));

        folder
            .store(&named("tally"), PluginKind::Module, b"first")
            .unwrap();
        folder
            .store(&named("tally"), PluginKind::Module, b"second")
            .unwrap();

        let module = folder.plugin(&named("tally")).unwrap().path;
        assert_eq!(fs::read(&module).unwrap(), b"second");
        assert_eq!(folder.list().unwrap(), [named("tally")]);

        folder.remove(&named("tally"));
        assert_eq!(folder.list().unwrap(), []);
        assert!(!module.with_extension(TEMPORARY_EXTENSION).exists());
    }

    #[cfg(unix)]
    #[test]
    fn storing_does_not_write_through_a_link_left_in_the_folder() {
        let temporary = TemporaryFolder::new("folder-through");
        let folder = PluginFolder::new(temporary.path().join("plugins"));
        let outside = temporary.path().join("outside.txt");
        fs::write(&outside, b"kept").unwrap();
        fs::create_dir(temporary.path().join("plugins")).unwrap();
        for link in ["tally.temporary", "tally.wasm"] {
            std::os::unix::fs::symlink(&outside, temporary.path().join("plugins").join(link))
                .unwrap();
        }

        folder
            .store(&named("tally"), PluginKind::Module, b"module")
            .unwrap();

        assert_eq!(fs::read(&outside).unwrap(), b"kept");
        let module = folder.plugin(&named("tally")).unwrap().path;
        assert!(!module.is_symlink());
        assert_eq!(fs::read(module).unwrap(), b"module");
    }

    #[test]
    fn a_module_stored_over_another_spelling_of_its_name_takes_its_place() {
        let temporary = TemporaryFolder::new("folder-spelling");
        let folder = PluginFolder::new(temporary.path().to_path_buf());
        fs::write(temporary.path().join("Tally.wasm"), b"old").unwrap();

        folder
            .store(&named("tally"), PluginKind::Module, b"new")
            .unwrap();

        let names: Vec<String> = fs::read_dir(temporary.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["tally.wasm"]);
        assert_eq!(folder.list().unwrap(), [named("tally")]);
        assert_eq!(
            fs::read(folder.plugin(&named("tally")).unwrap().path).unwrap(),
            b"new"
        );
    }

    #[test]
    fn a_folder_lists_no_more_plugins_than_blossom_keeps() {
        let temporary = TemporaryFolder::new("folder-many");
        let folder = PluginFolder::new(temporary.path().to_path_buf());
        for number in 0..MAXIMUM_PLUGIN_COUNT + 6 {
            fs::write(
                temporary.path().join(format!("p{number:03}.wasm")),
                b"module",
            )
            .unwrap();
        }

        let listed = folder.list().unwrap();

        assert_eq!(listed.len(), MAXIMUM_PLUGIN_COUNT);
        assert_eq!(listed[0], named("p000"));
    }

    #[test]
    fn a_module_that_cannot_be_stored_leaves_nothing_behind() {
        let temporary = TemporaryFolder::new("folder-failed");
        let folder = PluginFolder::new(temporary.path().to_path_buf());
        fs::create_dir(temporary.path().join("tally.wasm")).unwrap();
        fs::write(temporary.path().join("tally.wasm/kept"), b"kept").unwrap();

        assert!(
            folder
                .store(&named("tally"), PluginKind::Module, b"module")
                .is_err()
        );

        assert!(!temporary.path().join("tally.temporary").exists());
        assert!(temporary.path().join("tally.wasm/kept").exists());
    }

    #[test]
    fn a_name_that_points_outside_the_folder_reaches_no_file() {
        let temporary = TemporaryFolder::new("folder-outside");
        let folder = PluginFolder::new(temporary.path().join("plugins"));
        let outside = temporary.path().join("configuration.wasm");
        fs::write(&outside, b"kept").unwrap();

        for name in ["../configuration", "..", "", "plugins/../../configuration"] {
            assert_eq!(folder.plugin(&named(name)), None, "{name:?}");
            assert!(
                folder
                    .store(&named(name), PluginKind::Module, b"overwritten")
                    .is_err()
            );
            folder.remove(&named(name));
        }

        assert_eq!(fs::read(&outside).unwrap(), b"kept");
    }

    fn named(name: &str) -> PluginIdentifier {
        PluginIdentifier(name.to_owned())
    }
}
