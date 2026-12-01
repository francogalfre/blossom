use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use blossom_application::configuration::{AdapterCommand, Configuration};
use blossom_application::ports::{ConfigurationStore, StorageError};
use blossom_application::preferences::Preferences;
use serde_json::{Map, Value};

use super::document::ConfigurationDocument;
use super::preferences::PreferencesDocument;

const PREFERENCES_KEY: &str = "preferences";
const TEMPORARY_EXTENSION: &str = "temporary";

pub struct FileConfigurationStore {
    path: PathBuf,
}

impl FileConfigurationStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ConfigurationStore for FileConfigurationStore {
    fn load(&self) -> Result<Configuration, StorageError> {
        let failure = |reason: String| StorageError {
            location: self.path.display().to_string(),
            reason,
        };

        let Some(text) = self.read().map_err(|error| failure(error.to_string()))? else {
            return Ok(Configuration::default());
        };
        let document: ConfigurationDocument =
            serde_json::from_str(&text).map_err(|error| failure(error.to_string()))?;

        let working_directory = self.path.parent().unwrap_or(Path::new(".")).to_path_buf();
        Ok(Configuration {
            adapters: document
                .adapters
                .into_iter()
                .map(|adapter| AdapterCommand {
                    program: adapter.command,
                    arguments: adapter.arguments,
                    working_directory: working_directory.clone(),
                })
                .collect(),
            preferences: document.preferences.into(),
        })
    }

    fn save(&self, preferences: &Preferences) {
        let _ = self.write(preferences);
    }
}

impl FileConfigurationStore {
    fn read(&self) -> io::Result<Option<String>> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn write(&self, preferences: &Preferences) -> io::Result<()> {
        let mut document: Map<String, Value> = match self.read()? {
            Some(text) => serde_json::from_str(&text)?,
            None => Map::new(),
        };
        let known = serde_json::to_value(PreferencesDocument::from(preferences))?;
        match document.get_mut(PREFERENCES_KEY) {
            Some(stored) => merge(stored, known),
            None => {
                document.insert(PREFERENCES_KEY.to_owned(), known);
            }
        }
        let mut text = serde_json::to_string_pretty(&document)?;
        text.push('\n');

        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let destination = fs::canonicalize(&self.path).unwrap_or_else(|_| self.path.clone());
        let temporary = destination.with_extension(TEMPORARY_EXTENSION);
        let mut file = File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(temporary, destination)
    }
}

fn merge(stored: &mut Value, known: Value) {
    match (stored, known) {
        (Value::Object(stored), Value::Object(known)) => {
            for (key, value) in known {
                match stored.get_mut(&key) {
                    Some(stored) => merge(stored, value),
                    None => {
                        stored.insert(key, value);
                    }
                }
            }
        }
        (stored, known) => *stored = known,
    }
}

#[cfg(test)]
mod tests {
    use blossom_application::preferences::{Accent, Scheme, Screen, Shortcut};

    use super::*;

    struct TemporaryFolder(PathBuf);

    impl TemporaryFolder {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("blossom-{}-{name}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn store(&self) -> FileConfigurationStore {
            FileConfigurationStore::new(self.file())
        }

        fn file(&self) -> PathBuf {
            self.0.join("nested").join("configuration.json")
        }

        fn write(&self, text: &str) {
            fs::create_dir_all(self.file().parent().unwrap()).unwrap();
            fs::write(self.file(), text).unwrap();
        }
    }

    impl Drop for TemporaryFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_missing_file_yields_the_defaults() {
        let folder = TemporaryFolder::new("missing");

        assert_eq!(folder.store().load().unwrap(), Configuration::default());
    }

    #[test]
    fn a_file_from_before_the_preferences_yields_their_defaults() {
        let folder = TemporaryFolder::new("older");
        folder.write(r#"{ "adapters": [{ "command": "bun", "arguments": ["run"] }] }"#);

        let configuration = folder.store().load().unwrap();

        assert_eq!(configuration.preferences, Preferences::default());
        assert_eq!(
            configuration.adapters,
            [AdapterCommand {
                program: "bun".to_owned(),
                arguments: vec!["run".to_owned()],
                working_directory: folder.file().parent().unwrap().to_path_buf(),
            }]
        );
    }

    #[test]
    fn a_preference_the_file_lacks_keeps_its_default() {
        let folder = TemporaryFolder::new("partial");
        folder.write(r#"{ "preferences": { "scheme": "dark", "playsDoneSound": true } }"#);

        assert_eq!(
            folder.store().load().unwrap(),
            Configuration {
                adapters: Vec::new(),
                preferences: Preferences {
                    scheme: Scheme::Dark,
                    plays_done_sound: true,
                    ..Preferences::default()
                },
            }
        );
    }

    #[test]
    fn a_preference_with_an_unknown_value_is_an_error() {
        let folder = TemporaryFolder::new("unknown");
        folder.write(r#"{ "preferences": { "accent": "amber" } }"#);

        assert!(folder.store().load().is_err());
    }

    #[test]
    fn a_shortcut_without_modifiers_in_the_file_holds_none() {
        let folder = TemporaryFolder::new("shortcut");
        folder.write(r#"{ "preferences": { "commandShortcut": { "key": "K" } } }"#);

        assert_eq!(
            folder.store().load().unwrap(),
            Configuration {
                adapters: Vec::new(),
                preferences: Preferences {
                    command_shortcut: Shortcut {
                        key: "K".to_owned(),
                        holds_command: false,
                        holds_control: false,
                        holds_option: false,
                        holds_shift: false,
                    },
                    ..Preferences::default()
                },
            }
        );
    }

    #[test]
    fn saved_preferences_survive_a_restart() {
        let folder = TemporaryFolder::new("restart");
        let preferences = Preferences {
            opens_at_login: false,
            screen: Screen::Main,
            hides_in_full_screen: false,
            hides_until_needed: true,
            scheme: Scheme::Light,
            accent: Accent::Violet,
            plays_needs_you_sound: false,
            plays_failed_sound: false,
            plays_done_sound: true,
            plays_haptics: false,
            command_shortcut: Shortcut {
                key: "K".to_owned(),
                holds_command: true,
                holds_control: false,
                holds_option: false,
                holds_shift: true,
            },
            checks_for_updates: true,
        };

        folder.store().save(&preferences);

        assert_eq!(
            folder.store().load().unwrap(),
            Configuration {
                adapters: Vec::new(),
                preferences,
            }
        );
        assert!(!folder.file().with_extension(TEMPORARY_EXTENSION).exists());
    }

    #[test]
    fn saving_keeps_what_the_file_already_said() {
        let folder = TemporaryFolder::new("keeps");
        folder.write(
            r#"{
                "adapters": [{ "command": "bun", "later": true }],
                "preferences": {
                    "scheme": "dark",
                    "later": "kept",
                    "commandShortcut": { "key": "K", "command": true, "code": 40 }
                },
                "unknown": [1, 2]
            }"#,
        );
        let store = folder.store();
        let adapters = store.load().unwrap().adapters;

        store.save(&Preferences {
            accent: Accent::Sky,
            ..Preferences::default()
        });
        store.save(&Preferences {
            accent: Accent::Graphite,
            ..Preferences::default()
        });

        let saved = store.load().unwrap();
        assert_eq!(saved.adapters, adapters);
        assert_eq!(saved.preferences.accent, Accent::Graphite);
        let document: Value =
            serde_json::from_str(&fs::read_to_string(folder.file()).unwrap()).unwrap();
        assert_eq!(document["unknown"], serde_json::json!([1, 2]));
        assert_eq!(document["adapters"][0]["later"], Value::Bool(true));
        assert_eq!(document["preferences"]["later"], "kept");
        assert_eq!(document["preferences"]["commandShortcut"]["code"], 40);
        assert_eq!(document["preferences"]["commandShortcut"]["key"], "Space");
        assert_eq!(document["preferences"]["scheme"], "system");
    }

    #[cfg(unix)]
    #[test]
    fn saving_writes_through_a_link_to_the_file() {
        let folder = TemporaryFolder::new("link");
        let linked = folder.0.join("linked.json");
        fs::write(&linked, "{}").unwrap();
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&linked, folder.file()).unwrap();

        folder.store().save(&Preferences {
            scheme: Scheme::Dark,
            ..Preferences::default()
        });

        assert!(folder.file().is_symlink());
        assert!(fs::read_to_string(linked).unwrap().contains("dark"));
        assert_eq!(
            folder.store().load().unwrap().preferences.scheme,
            Scheme::Dark
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_as_json_is_left_alone() {
        let folder = TemporaryFolder::new("broken");
        folder.write("{ not json");

        folder.store().save(&Preferences::default());

        assert_eq!(fs::read_to_string(folder.file()).unwrap(), "{ not json");
    }
}
