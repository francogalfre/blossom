use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use blossom_application::acting::Folder;
use blossom_application::catalog::CatalogRecord;
use blossom_application::configuration::{Configuration, ConfiguredAdapter};
use blossom_application::plugin::{PluginIdentifier, PluginRecord, PluginSettings};
use blossom_application::ports::{ConfigurationStore, NotSaved, StorageError};
use blossom_application::preferences::Preferences;
use blossom_application::state::IntroductionStep;
use blossom_application::worktree::MadeWorktree;
use serde_json::{Map, Value};

use super::catalog::CatalogDocument;
use super::document::{AdapterDocument, ConfigurationDocument};
use super::introduction::IntroductionDocument;
use super::plugins;
use super::preferences::PreferencesDocument;
use super::records;
use super::state::StateDocument;
use super::worktrees::WorktreeDocument;

const ADAPTERS_KEY: &str = "adapters";
const ACTING_KEY: &str = "acting";
const PREFERENCES_KEY: &str = "preferences";
const PLUGINS_KEY: &str = "plugins";
const CATALOG_KEY: &str = "catalog";
const INTRODUCTION_KEY: &str = "introduction";
const FOLDERS_KEY: &str = "folders";
const WORKTREES_KEY: &str = "worktrees";
const TEMPORARY_EXTENSION: &str = "temporary";
const STATE_FILE: &str = "state.json";

pub struct FileConfigurationStore {
    path: PathBuf,
}

impl FileConfigurationStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn folder(&self) -> PathBuf {
        self.path
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf()
    }
}

impl ConfigurationStore for FileConfigurationStore {
    fn load(&self) -> Result<Configuration, StorageError> {
        let failure = |reason: String| StorageError {
            location: self.path.display().to_string(),
            reason,
        };

        let mut state = self.state()?;
        let introduction = state.as_mut().and_then(|state| state.introduction.take());
        let plugin_records = records::records(
            state
                .as_mut()
                .map(|state| std::mem::take(&mut state.plugins))
                .unwrap_or_default(),
        );
        let folders: Vec<Folder> = state
            .as_mut()
            .map(|state| std::mem::take(&mut state.folders))
            .unwrap_or_default()
            .iter()
            .filter_map(|path| Folder::chosen(path))
            .collect();
        let worktrees: Vec<MadeWorktree> = state
            .as_mut()
            .map(|state| std::mem::take(&mut state.worktrees))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|value| serde_json::from_value::<WorktreeDocument>(value).ok())
            .filter_map(|document| document.made())
            .collect();
        let kept = state.and_then(|state| state.catalog);
        let Some(text) = read(&self.path).map_err(|error| failure(error.to_string()))? else {
            if kept.is_none() {
                self.move_catalog();
            }
            return Ok(Configuration {
                is_new: true,
                catalog: kept.unwrap_or_default().into(),
                plugin_records,
                folders,
                worktrees,
                ..Configuration::default()
            });
        };
        let document: ConfigurationDocument =
            serde_json::from_str(&text).map_err(|error| failure(error.to_string()))?;
        let catalog = match kept {
            Some(catalog) => catalog,
            None => {
                self.move_catalog();
                document
                    .catalog
                    .and_then(|catalog| serde_json::from_value(catalog).ok())
                    .unwrap_or_default()
            }
        };

        let adapters = document
            .adapters
            .into_iter()
            .map(ConfiguredAdapter::try_from)
            .collect::<Result<_, _>>()
            .map_err(failure)?;
        Ok(Configuration {
            adapters,
            preferences: document.preferences.into(),
            is_new: false,
            plugins: plugins::settings(document.plugins),
            plugin_records,
            catalog: catalog.into(),
            introduction: introduction
                .or(document.introduction)
                .map(IntroductionStep::from),
            folders,
            worktrees,
        })
    }

    fn save_preferences(&self, preferences: &Preferences) -> Result<(), NotSaved> {
        self.update(|document| {
            let known = serde_json::to_value(PreferencesDocument::from(preferences))?;
            match document.get_mut(PREFERENCES_KEY) {
                Some(stored) => merge(stored, known),
                None => {
                    document.insert(PREFERENCES_KEY.to_owned(), known);
                }
            }
            Ok(())
        })
        .map_err(|_| NotSaved)
    }

    fn save_adapters(&self, adapters: &[ConfiguredAdapter]) -> Result<(), NotSaved> {
        self.update(|document| {
            let mut stored = match document.remove(ADAPTERS_KEY) {
                Some(Value::Array(entries)) => entries,
                _ => Vec::new(),
            };
            let mut entries = Vec::new();
            for adapter in adapters {
                let position = stored.iter().position(|entry| names(entry, adapter));
                let mut entry = position.map_or_else(
                    || Value::Object(Map::new()),
                    |position| stored.remove(position),
                );
                merge(
                    &mut entry,
                    serde_json::to_value(AdapterDocument::from(adapter))?,
                );
                if let Value::Object(fields) = &mut entry
                    && adapter.acting_agents.is_empty()
                {
                    fields.remove(ACTING_KEY);
                }
                entries.push(entry);
            }
            document.insert(ADAPTERS_KEY.to_owned(), Value::Array(entries));
            Ok(())
        })
        .map_err(|_| NotSaved)
    }

    fn save_plugins(
        &self,
        settings: &BTreeMap<PluginIdentifier, PluginSettings>,
    ) -> Result<(), NotSaved> {
        self.update(|document| {
            let known = serde_json::to_value(plugins::document(settings))?;
            match document.get_mut(PLUGINS_KEY) {
                Some(stored) => replace(stored, known),
                None => {
                    document.insert(PLUGINS_KEY.to_owned(), known);
                }
            }
            Ok(())
        })
        .map_err(|_| NotSaved)
    }

    fn save_catalog(&self, record: &CatalogRecord) -> Result<(), NotSaved> {
        update(&self.state_path(), |document| {
            let known = serde_json::to_value(CatalogDocument::from(record))?;
            match document.get_mut(CATALOG_KEY) {
                Some(stored) => merge(stored, known),
                None => {
                    document.insert(CATALOG_KEY.to_owned(), known);
                }
            }
            Ok(())
        })
        .map_err(|_| NotSaved)
    }

    fn save_plugin_records(
        &self,
        records: &BTreeMap<PluginIdentifier, PluginRecord>,
    ) -> Result<(), NotSaved> {
        update(&self.state_path(), |document| {
            let known = serde_json::to_value(records::document(records))?;
            document.insert(PLUGINS_KEY.to_owned(), known);
            Ok(())
        })
        .map_err(|_| NotSaved)
    }

    fn save_introduction(&self, introduction: Option<IntroductionStep>) -> Result<(), NotSaved> {
        update(&self.state_path(), |document| {
            match introduction {
                Some(step) => {
                    let known = serde_json::to_value(IntroductionDocument::from(step))?;
                    document.insert(INTRODUCTION_KEY.to_owned(), known);
                }
                None => {
                    document.remove(INTRODUCTION_KEY);
                }
            }
            Ok(())
        })
        .map_err(|_| NotSaved)?;
        let is_in_the_configuration = read(&self.path)
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Map<String, Value>>(&text).ok())
            .is_some_and(|document| document.contains_key(INTRODUCTION_KEY));
        if is_in_the_configuration {
            self.update(|document| {
                document.remove(INTRODUCTION_KEY);
                Ok(())
            })
            .map_err(|_| NotSaved)?;
        }
        Ok(())
    }

    fn save_folders(&self, folders: &[Folder]) -> Result<(), NotSaved> {
        update(&self.state_path(), |document| {
            if folders.is_empty() {
                document.remove(FOLDERS_KEY);
            } else {
                let paths = folders.iter().map(Folder::path).collect::<Vec<_>>();
                document.insert(FOLDERS_KEY.to_owned(), serde_json::to_value(paths)?);
            }
            Ok(())
        })
        .map_err(|_| NotSaved)
    }

    fn save_worktrees(&self, worktrees: &[MadeWorktree]) -> Result<(), NotSaved> {
        update(&self.state_path(), |document| {
            if worktrees.is_empty() {
                document.remove(WORKTREES_KEY);
            } else {
                let documents: Vec<WorktreeDocument> =
                    worktrees.iter().map(WorktreeDocument::of).collect();
                document.insert(WORKTREES_KEY.to_owned(), serde_json::to_value(documents)?);
            }
            Ok(())
        })
        .map_err(|_| NotSaved)
    }
}

impl FileConfigurationStore {
    fn state_path(&self) -> PathBuf {
        self.folder().join(STATE_FILE)
    }

    fn move_catalog(&self) {
        let earlier = read(&self.path)
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Map<String, Value>>(&text).ok())
            .and_then(|mut document| document.remove(CATALOG_KEY));
        let has_earlier = earlier.is_some();
        let moved = earlier
            .filter(|catalog| serde_json::from_value::<CatalogDocument>(catalog.clone()).is_ok())
            .unwrap_or_else(|| Value::Object(Map::new()));
        let is_kept = update(&self.state_path(), |document| {
            document.entry(CATALOG_KEY.to_owned()).or_insert(moved);
            Ok(())
        })
        .is_ok();
        if is_kept && has_earlier {
            let _ = self.update(|document| {
                document.remove(CATALOG_KEY);
                Ok(())
            });
        }
    }

    fn state(&self) -> Result<Option<StateDocument>, StorageError> {
        let failure = |reason: String| StorageError {
            location: self.state_path().display().to_string(),
            reason,
        };
        read(&self.state_path())
            .map_err(|error| failure(error.to_string()))?
            .map(|text| serde_json::from_str(&text).map_err(|error| failure(error.to_string())))
            .transpose()
    }

    fn update(
        &self,
        change: impl FnOnce(&mut Map<String, Value>) -> serde_json::Result<()>,
    ) -> io::Result<()> {
        update(&self.path, change)
    }
}

fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn update(
    path: &Path,
    change: impl FnOnce(&mut Map<String, Value>) -> serde_json::Result<()>,
) -> io::Result<()> {
    let mut document: Map<String, Value> = match read(path)? {
        Some(text) => serde_json::from_str(&text)?,
        None => Map::new(),
    };
    change(&mut document)?;
    let mut text = serde_json::to_string_pretty(&document)?;
    text.push('\n');

    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let destination = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let temporary = destination.with_extension(TEMPORARY_EXTENSION);
    let mut file = File::create(&temporary)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(temporary, destination)
}

fn names(entry: &Value, adapter: &ConfiguredAdapter) -> bool {
    serde_json::from_value::<AdapterDocument>(entry.clone())
        .is_ok_and(|document| document.names(&adapter.source))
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

fn replace(stored: &mut Value, known: Value) {
    if let (Value::Object(stored), Value::Object(known)) = (&mut *stored, &known) {
        stored.retain(|key, _| known.contains_key(key));
    }
    merge(stored, known);
}

#[cfg(test)]
mod tests {
    use blossom_application::configuration::{AdapterCommand, AdapterSource};
    use blossom_application::package::PackageIdentifier;
    use blossom_application::plugin::{Access, FolderName, SettingKey};
    use blossom_application::preferences::{
        Accent, DoneThreshold, LimitThreshold, PeekGrouping, Scheme, Screen, Shortcut,
    };
    use blossom_application::worktree::WorktreeName;
    use blossom_domain::agent::AgentIdentifier;
    use blossom_domain::time::EpochMilliseconds;

    use super::*;
    use crate::temporary::TemporaryFolder;

    impl TemporaryFolder {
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

        fn state(&self) -> PathBuf {
            self.0.join("nested").join("state.json")
        }

        fn document(&self, path: &Path) -> Value {
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
        }
    }

    #[test]
    fn a_missing_file_yields_the_defaults_and_says_it_is_new_until_it_is_written() {
        let folder = TemporaryFolder::new("missing");
        let defaults = Configuration {
            is_new: true,
            ..Configuration::default()
        };

        assert_eq!(folder.store().load().unwrap(), defaults);

        folder
            .store()
            .save_preferences(&defaults.preferences)
            .unwrap();

        assert_eq!(folder.store().load().unwrap(), Configuration::default());
    }

    #[test]
    fn a_file_from_before_the_preferences_yields_their_defaults() {
        let folder = TemporaryFolder::new("older");
        folder.write(r#"{ "adapters": [{ "command": "bun", "arguments": ["run"] }] }"#);

        let configuration = folder.store().load().unwrap();

        assert_eq!(configuration.preferences, Preferences::default());
        assert_eq!(configuration.adapters, [adapter("bun run", true)]);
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
                is_new: false,
                plugins: BTreeMap::new(),
                plugin_records: BTreeMap::new(),
                catalog: CatalogRecord::default(),
                introduction: None,
                folders: Vec::new(),
                worktrees: Vec::new(),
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
    fn the_step_of_an_introduction_left_halfway_survives_a_restart_and_leaves_when_it_ends() {
        let folder = TemporaryFolder::new("introduction");
        folder.write(r#"{ "preferences": { "scheme": "dark" }, "mine": 1 }"#);

        folder
            .store()
            .save_introduction(Some(IntroductionStep::Agents))
            .unwrap();
        assert_eq!(
            folder.store().load().unwrap().introduction,
            Some(IntroductionStep::Agents)
        );

        assert_eq!(
            folder.document(&folder.state())["introduction"],
            serde_json::json!("agents")
        );
        assert!(
            !fs::read_to_string(folder.file())
                .unwrap()
                .contains("introduction")
        );

        folder.store().save_introduction(None).unwrap();
        let text = fs::read_to_string(folder.file()).unwrap();
        assert!(!text.contains("introduction"));
        assert!(
            !fs::read_to_string(folder.state())
                .unwrap()
                .contains("introduction")
        );
        assert!(text.contains(r#""mine": 1"#));
        assert_eq!(folder.store().load().unwrap().introduction, None);
        assert_eq!(
            folder.store().load().unwrap().preferences.scheme,
            Scheme::Dark
        );

        folder.write(r#"{ "introduction": "later" }"#);
        assert!(folder.store().load().is_err());
    }

    #[test]
    fn the_threshold_for_done_is_one_of_five_numbers_of_seconds() {
        let folder = TemporaryFolder::new("threshold");
        folder.write(r#"{ "preferences": { "doneThreshold": 120 } }"#);
        assert_eq!(
            folder.store().load().unwrap().preferences.done_threshold,
            DoneThreshold::TwoMinutes
        );

        folder.write(r#"{ "preferences": { "doneThreshold": 45 } }"#);
        assert!(folder.store().load().is_err());
    }

    #[test]
    fn the_threshold_for_limits_is_off_or_one_of_four_shares() {
        let folder = TemporaryFolder::new("limits");
        folder.write(r#"{ "preferences": { "limitThreshold": 95 } }"#);
        let preferences = folder.store().load().unwrap().preferences;
        assert_eq!(preferences.limit_threshold, LimitThreshold::NinetyFive);
        assert!(!preferences.asks_command_lines_for_limits);

        folder.write(r#"{ "preferences": { "limitThreshold": 0 } }"#);
        assert_eq!(
            folder.store().load().unwrap().preferences.limit_threshold,
            LimitThreshold::Off
        );

        folder.write(r#"{ "preferences": { "limitThreshold": 60 } }"#);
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
                is_new: false,
                plugins: BTreeMap::new(),
                plugin_records: BTreeMap::new(),
                catalog: CatalogRecord::default(),
                introduction: None,
                folders: Vec::new(),
                worktrees: Vec::new(),
            }
        );
    }

    #[test]
    fn saved_preferences_survive_a_restart() {
        let folder = TemporaryFolder::new("restart");
        let preferences = Preferences {
            opens_at_login: true,
            screen: Screen::Main,
            hides_in_full_screen: false,
            counts_apps_that_fill_the_screen: true,
            hides_until_needed: true,
            scheme: Scheme::Light,
            accent: Accent::Violet,
            plays_needs_you_sound: false,
            plays_failed_sound: false,
            plays_done_sound: true,
            plays_haptics: false,
            done_threshold: DoneThreshold::OneMinute,
            limit_threshold: LimitThreshold::Ninety,
            asks_command_lines_for_limits: true,
            command_shortcut: Shortcut {
                key: "K".to_owned(),
                holds_command: true,
                holds_control: false,
                holds_option: false,
                holds_shift: true,
            },
            checks_for_updates: true,
            shows_what_requests_would_do: false,
            shows_what_sessions_changed: false,
            peek_grouping: PeekGrouping::Project,
        };

        folder.store().save_preferences(&preferences).unwrap();

        assert_eq!(
            folder.store().load().unwrap(),
            Configuration {
                adapters: Vec::new(),
                preferences,
                is_new: false,
                plugins: BTreeMap::new(),
                plugin_records: BTreeMap::new(),
                catalog: CatalogRecord::default(),
                introduction: None,
                folders: Vec::new(),
                worktrees: Vec::new(),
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

        store
            .save_preferences(&Preferences {
                accent: Accent::Sky,
                ..Preferences::default()
            })
            .unwrap();
        store
            .save_preferences(&Preferences {
                accent: Accent::Graphite,
                ..Preferences::default()
            })
            .unwrap();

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

    #[test]
    fn an_adapter_is_on_unless_the_file_says_otherwise() {
        let folder = TemporaryFolder::new("enabled");
        folder.write(
            r#"{ "adapters": [
                { "command": "bun", "arguments": ["run", "mock.ts"] },
                { "command": "/opt/other", "enabled": false },
                { "command": "third", "enabled": true }
            ] }"#,
        );

        assert_eq!(
            folder.store().load().unwrap().adapters,
            [
                adapter("bun run mock.ts", true),
                adapter("/opt/other", false),
                adapter("third", true)
            ]
        );
    }

    #[test]
    fn an_adapter_names_a_package_or_a_command_and_never_both() {
        let folder = TemporaryFolder::new("packages");
        folder.write(
            r#"{ "adapters": [
                { "package": "claude" },
                { "package": "actions", "arguments": ["you/app"], "enabled": false },
                { "command": "bun", "arguments": ["run", "mock.ts"] },
                { "package": "../claude" }
            ] }"#,
        );

        assert_eq!(
            folder.store().load().unwrap().adapters,
            [
                package("claude", &[], true),
                package("actions", &["you/app"], false),
                adapter("bun run mock.ts", true),
                package("../claude", &[], true)
            ]
        );

        for entry in [
            r#"{ "package": "claude", "command": "bun" }"#,
            r#"{ "arguments": ["run"] }"#,
        ] {
            folder.write(&format!(r#"{{ "adapters": [{entry}] }}"#));
            assert!(folder.store().load().is_err(), "{entry}");
        }
    }

    #[test]
    fn saved_adapters_survive_a_restart_in_a_file_that_did_not_exist() {
        let folder = TemporaryFolder::new("adapters");
        let adapters = [
            adapter("bun run mock.ts", true),
            adapter("/opt/other", false),
            package("actions", &["you/app"], true),
        ];

        folder.store().save_adapters(&adapters).unwrap();

        assert_eq!(
            folder.store().load().unwrap(),
            Configuration {
                adapters: adapters.to_vec(),
                preferences: Preferences::default(),
                is_new: false,
                plugins: BTreeMap::new(),
                plugin_records: BTreeMap::new(),
                catalog: CatalogRecord::default(),
                introduction: None,
                folders: Vec::new(),
                worktrees: Vec::new(),
            }
        );
    }

    #[test]
    fn the_agents_acting_is_on_for_survive_a_restart_and_leave_the_file_when_it_is_off() {
        let folder = TemporaryFolder::new("acting");
        let acting = ConfiguredAdapter {
            acting_agents: vec![AgentIdentifier("aurora".to_owned())],
            ..adapter("bun run mock.ts", true)
        };

        folder
            .store()
            .save_adapters(std::slice::from_ref(&acting))
            .unwrap();
        assert_eq!(folder.store().load().unwrap().adapters, [acting]);
        assert_eq!(
            folder.document(&folder.file())["adapters"][0]["acting"],
            serde_json::json!(["aurora"])
        );

        folder
            .store()
            .save_adapters(&[adapter("bun run mock.ts", true)])
            .unwrap();
        assert_eq!(
            folder.document(&folder.file())["adapters"][0].get("acting"),
            None
        );
    }

    #[test]
    fn saving_the_adapters_keeps_what_the_file_says_about_the_ones_that_stay() {
        let folder = TemporaryFolder::new("list");
        folder.write(
            r#"{
                "adapters": [
                    { "command": "bun", "arguments": ["run", "mock.ts"], "later": "kept" },
                    { "command": "gone", "later": "dropped" },
                    { "command": "bun", "arguments": ["run", "other.ts"], "note": 2 }
                ],
                "preferences": { "scheme": "dark", "later": true },
                "unknown": [1, 2]
            }"#,
        );
        let store = folder.store();

        store
            .save_adapters(&[
                adapter("bun run other.ts", false),
                adapter("new --flag", true),
                adapter("bun run mock.ts", true),
            ])
            .unwrap();

        let document: Value =
            serde_json::from_str(&fs::read_to_string(folder.file()).unwrap()).unwrap();
        assert_eq!(
            document["adapters"],
            serde_json::json!([
                { "command": "bun", "arguments": ["run", "other.ts"], "enabled": false, "note": 2 },
                { "command": "new", "arguments": ["--flag"], "enabled": true },
                { "command": "bun", "arguments": ["run", "mock.ts"], "enabled": true, "later": "kept" }
            ])
        );
        assert_eq!(
            document["preferences"],
            serde_json::json!({ "scheme": "dark", "later": true })
        );
        assert_eq!(document["unknown"], serde_json::json!([1, 2]));
    }

    #[test]
    fn saving_the_adapters_replaces_a_list_that_is_not_one() {
        let folder = TemporaryFolder::new("shape");
        folder.write(r#"{ "adapters": "bun", "unknown": 1 }"#);

        folder
            .store()
            .save_adapters(&[adapter("bun", true)])
            .unwrap();

        let document: Value =
            serde_json::from_str(&fs::read_to_string(folder.file()).unwrap()).unwrap();
        assert_eq!(
            document,
            serde_json::json!({
                "adapters": [{ "command": "bun", "arguments": [], "enabled": true }],
                "unknown": 1
            })
        );
    }

    #[test]
    fn the_folder_of_the_store_is_the_one_that_holds_its_file() {
        let folder = TemporaryFolder::new("holds");

        assert_eq!(folder.store().folder(), folder.0.join("nested"));
        assert_eq!(
            FileConfigurationStore::new(PathBuf::from("configuration.json")).folder(),
            PathBuf::from(".")
        );
    }

    #[test]
    fn saving_the_preferences_leaves_the_adapters_of_the_file_as_they_are() {
        let folder = TemporaryFolder::new("untouched");
        folder.write(r#"{ "adapters": [{ "command": "bun" }, { "command": "by hand" }] }"#);

        folder
            .store()
            .save_preferences(&Preferences::default())
            .unwrap();

        let document: Value =
            serde_json::from_str(&fs::read_to_string(folder.file()).unwrap()).unwrap();
        assert_eq!(
            document["adapters"],
            serde_json::json!([{ "command": "bun" }, { "command": "by hand" }])
        );
    }

    #[cfg(unix)]
    #[test]
    fn saving_writes_through_a_link_to_the_file() {
        let folder = TemporaryFolder::new("link");
        let linked = folder.0.join("linked.json");
        fs::write(&linked, "{}").unwrap();
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&linked, folder.file()).unwrap();

        folder
            .store()
            .save_preferences(&Preferences {
                scheme: Scheme::Dark,
                ..Preferences::default()
            })
            .unwrap();

        assert!(folder.file().is_symlink());
        assert!(fs::read_to_string(linked).unwrap().contains("dark"));
        assert_eq!(
            folder.store().load().unwrap().preferences.scheme,
            Scheme::Dark
        );
    }

    #[test]
    fn a_write_that_fails_is_reported() {
        let folder = TemporaryFolder::new("blocked");
        fs::write(folder.0.join("nested"), "a file where the folder goes").unwrap();

        assert_eq!(
            folder.store().save_preferences(&Preferences::default()),
            Err(NotSaved)
        );
        assert_eq!(
            folder.store().save_adapters(&[adapter("bun", true)]),
            Err(NotSaved)
        );
        assert_eq!(
            folder
                .store()
                .save_plugins(&plugin_settings([("tally", true)])),
            Err(NotSaved)
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_as_json_is_left_alone_and_reported() {
        let folder = TemporaryFolder::new("broken");
        folder.write("{ not json");

        let preferences = folder.store().save_preferences(&Preferences::default());
        let adapters = folder.store().save_adapters(&[adapter("bun", true)]);
        let plugins = folder
            .store()
            .save_plugins(&plugin_settings([("tally", true)]));

        assert_eq!(preferences, Err(NotSaved));
        assert_eq!(adapters, Err(NotSaved));
        assert_eq!(plugins, Err(NotSaved));
        assert_eq!(fs::read_to_string(folder.file()).unwrap(), "{ not json");
    }

    fn adapter(command_line: &str, is_enabled: bool) -> ConfiguredAdapter {
        ConfiguredAdapter {
            source: AdapterSource::Command(AdapterCommand::parse(command_line).unwrap()),
            is_enabled,
            acting_agents: Vec::new(),
        }
    }

    fn package(identifier: &str, arguments: &[&str], is_enabled: bool) -> ConfiguredAdapter {
        ConfiguredAdapter {
            source: AdapterSource::Package {
                identifier: PackageIdentifier(identifier.to_owned()),
                arguments: arguments.iter().map(|&word| word.to_owned()).collect(),
            },
            is_enabled,
            acting_agents: Vec::new(),
        }
    }

    #[test]
    fn a_plugin_the_file_does_not_turn_on_is_off() {
        let folder = TemporaryFolder::new("plugins");
        folder.write(r#"{ "plugins": { "tally": { "enabled": true }, "weather": {} } }"#);

        assert_eq!(
            folder.store().load().unwrap().plugins,
            plugin_settings([("tally", true), ("weather", false)])
        );
    }

    #[test]
    fn a_plugin_setting_with_a_value_that_is_not_one_is_an_error() {
        let folder = TemporaryFolder::new("plugins-invalid");
        folder.write(r#"{ "plugins": { "tally": { "enabled": "yes" } } }"#);

        assert!(folder.store().load().is_err());
    }

    #[test]
    fn saved_plugin_settings_survive_a_restart_and_a_removed_plugin_leaves_the_file() {
        let folder = TemporaryFolder::new("plugins-saved");
        folder.write(
            r#"{
                "adapters": [{ "command": "bun" }],
                "preferences": { "scheme": "dark" },
                "plugins": {
                    "tally": { "enabled": false, "later": "kept" },
                    "removed": { "enabled": true }
                }
            }"#,
        );
        let store = folder.store();
        let settings = plugin_settings([("tally", true), ("weather", false)]);

        store.save_plugins(&settings).unwrap();

        let saved = store.load().unwrap();
        assert_eq!(saved.plugins, settings);
        assert_eq!(saved.preferences.scheme, Scheme::Dark);
        assert_eq!(saved.adapters.len(), 1);
        let document: Value =
            serde_json::from_str(&fs::read_to_string(folder.file()).unwrap()).unwrap();
        assert_eq!(document["plugins"]["tally"]["later"], "kept");
        assert_eq!(document["plugins"].get("removed"), None);
    }

    #[test]
    fn what_a_plugin_was_granted_survives_a_restart_and_a_revocation_is_written() {
        let folder = TemporaryFolder::new("plugins-grants");
        folder.write(
            r#"{ "plugins": { "weather": { "enabled": true, "grants": { "network": ["old.example.com"], "later": "kept" } } } }"#,
        );
        let store = folder.store();
        assert_eq!(
            store.load().unwrap().plugins[&PluginIdentifier("weather".to_owned())]
                .granted
                .hosts,
            ["old.example.com".to_owned()].into()
        );
        let mut settings = plugin_settings([("weather", true)]);
        let weather = settings
            .get_mut(&PluginIdentifier("weather".to_owned()))
            .unwrap();
        weather.granted.hosts = ["api.example.com".to_owned()].into();
        weather.granted.sends = ["api.example.com".to_owned()].into();
        weather.granted.paths = ["~/.config/weather".to_owned()].into();
        weather.granted.folders =
            [(FolderName("place".to_owned()), "~/code/weather".to_owned())].into();
        weather.values = [(SettingKey("city".to_owned()), "Porto".to_owned())].into();
        weather.granted.sends_with_credential = ["api.example.com".to_owned()].into();
        weather.credentials = ["api.example.com".to_owned()].into();

        store.save_plugins(&settings).unwrap();
        assert_eq!(store.load().unwrap().plugins, settings);
        let document: Value =
            serde_json::from_str(&fs::read_to_string(folder.file()).unwrap()).unwrap();
        assert_eq!(
            document["plugins"]["weather"]["grants"],
            serde_json::json!({
                "network": ["api.example.com"],
                "sends": ["api.example.com"],
                "files": ["~/.config/weather"],
                "folders": [{ "name": "place", "path": "~/code/weather" }],
                "credentialed": ["api.example.com"],
                "later": "kept"
            })
        );
        assert_eq!(
            document["plugins"]["weather"]["credentials"],
            serde_json::json!(["api.example.com"])
        );
        assert_eq!(
            document["plugins"]["weather"]["settings"],
            serde_json::json!([{ "key": "city", "value": "Porto" }])
        );

        store
            .save_plugins(&plugin_settings([("weather", true)]))
            .unwrap();
        assert_eq!(
            store.load().unwrap().plugins,
            plugin_settings([("weather", true)])
        );
    }

    #[test]
    fn a_plugin_the_file_grants_nothing_has_nothing_granted() {
        let folder = TemporaryFolder::new("plugins-ungranted");
        folder.write(r#"{ "plugins": { "weather": { "enabled": true } } }"#);

        assert_eq!(
            folder.store().load().unwrap().plugins,
            plugin_settings([("weather", true)])
        );
    }

    #[test]
    fn the_sequence_and_the_revocations_of_the_catalog_survive_a_restart() {
        let folder = TemporaryFolder::new("catalog-record");
        folder.write(r#"{ "catalog": { "later": "kept" }, "plugins": {} }"#);
        let store = folder.store();
        assert_eq!(store.load().unwrap().catalog, CatalogRecord::default());
        let record = CatalogRecord {
            sequence: 4,
            digest: "cd".repeat(32),
            revoked: vec![blossom_application::catalog::Revocation {
                digest: "ab".repeat(32),
                identifier: "status".to_owned(),
                version: "0.1.0".to_owned(),
                reason: "It sent more than it said.".to_owned(),
            }],
            installed: vec!["ef".repeat(32)],
        };

        store.save_catalog(&record).unwrap();

        assert_eq!(store.load().unwrap().catalog, record);
        let state = folder.document(&folder.state());
        assert_eq!(state["catalog"]["sequence"], 4);
        assert_eq!(state["catalog"]["later"], "kept");
        let configuration = folder.document(&folder.file());
        assert_eq!(configuration.get("catalog"), None);
        assert_eq!(configuration["plugins"], serde_json::json!({}));
    }

    #[test]
    fn the_alarm_and_the_text_of_a_plugin_live_in_the_state_and_survive_a_restart() {
        let folder = TemporaryFolder::new("plugin-records");
        folder.write(r#"{ "plugins": {} }"#);
        let store = folder.store();
        let records = BTreeMap::from([(
            PluginIdentifier("focus".to_owned()),
            PluginRecord {
                alarm: Some(1_764_583_200),
                kept: r#"{"segment":"focus"}"#.to_owned(),
            },
        )]);

        store.save_plugin_records(&records).unwrap();

        assert_eq!(store.load().unwrap().plugin_records, records);
        let state = folder.document(&folder.state());
        assert_eq!(state["plugins"]["focus"]["alarm"], 1_764_583_200);
        assert_eq!(
            folder.document(&folder.file())["plugins"],
            serde_json::json!({})
        );
        store.save_plugin_records(&BTreeMap::new()).unwrap();
        assert!(store.load().unwrap().plugin_records.is_empty());
    }

    #[test]
    fn remembered_folders_live_in_the_state_survive_a_restart_and_leave_when_forgotten() {
        let folder = TemporaryFolder::new("folders");
        folder.write(r#"{ "preferences": {} }"#);
        let store = folder.store();
        let folders = vec![
            Folder::chosen("/Users/you/blossom").unwrap(),
            Folder::chosen("/Users/you/website").unwrap(),
        ];

        store.save_folders(&folders).unwrap();

        assert_eq!(store.load().unwrap().folders, folders);
        assert_eq!(
            folder.document(&folder.state())["folders"],
            serde_json::json!(["/Users/you/blossom", "/Users/you/website"])
        );
        assert!(
            !folder
                .document(&folder.file())
                .as_object()
                .unwrap()
                .contains_key("folders")
        );
        store.save_folders(&[]).unwrap();
        assert!(
            !fs::read_to_string(folder.state())
                .unwrap()
                .contains("folders")
        );
        assert!(store.load().unwrap().folders.is_empty());
    }

    #[test]
    fn made_worktrees_live_in_the_state_and_only_a_folder_next_to_its_repository_is_read_back() {
        let folder = TemporaryFolder::new("worktrees");
        folder.write(r#"{ "preferences": {} }"#);
        let store = folder.store();
        let repository = Folder::chosen("/Users/you/blossom").unwrap();
        let name = WorktreeName::of("fix tests").unwrap();
        let made = MadeWorktree {
            folder: MadeWorktree::folder_of(&repository, &name).unwrap(),
            name,
            repository,
            made_at: EpochMilliseconds(42),
        };

        store.save_worktrees(std::slice::from_ref(&made)).unwrap();

        assert_eq!(store.load().unwrap().worktrees, [made]);
        assert_eq!(
            folder.document(&folder.state())["worktrees"],
            serde_json::json!([{
                "folder": "/Users/you/blossom.worktrees/fix-tests",
                "branch": "blossom/fix-tests",
                "repository": "/Users/you/blossom",
                "madeAt": 42
            }])
        );
        fs::write(
            folder.state(),
            r#"{ "worktrees": [
                { "folder": "/Users/you", "branch": "blossom/you", "repository": "/Users", "madeAt": 1 },
                { "folder": "/Users/you/blossom.worktrees/x", "branch": "main", "repository": "/Users/you/blossom", "madeAt": 1 },
                { "folder": "/etc", "branch": "blossom/etc", "repository": "/Users/you/blossom", "madeAt": 1 },
                "nonsense"
            ] }"#,
        )
        .unwrap();
        assert!(store.load().unwrap().worktrees.is_empty());
        store.save_worktrees(&[]).unwrap();
        assert!(
            !fs::read_to_string(folder.state())
                .unwrap()
                .contains("worktrees")
        );
    }

    #[test]
    fn a_remembered_folder_the_core_would_not_take_is_dropped_when_it_is_read() {
        let folder = TemporaryFolder::new("folders-hostile");
        fs::create_dir_all(folder.0.join("nested")).unwrap();
        fs::write(
            folder.state(),
            r#"{ "folders": ["/Users/you/blossom", "relative", "/", "/Users/you/../other"] }"#,
        )
        .unwrap();

        assert_eq!(
            folder.store().load().unwrap().folders,
            [Folder::chosen("/Users/you/blossom").unwrap()]
        );
    }

    #[test]
    fn a_kept_text_past_its_limit_or_a_record_that_cannot_be_read_is_dropped() {
        let folder = TemporaryFolder::new("plugin-records-hostile");
        let flood = "x".repeat(4097);
        fs::create_dir_all(folder.0.join("nested")).unwrap();
        fs::write(
            folder.state(),
            format!(
                r#"{{ "plugins": {{ "flood": {{ "kept": "{flood}" }}, "broken": {{ "alarm": "soon" }}, "kept": {{ "kept": "fine" }} }} }}"#
            ),
        )
        .unwrap();

        let records = folder.store().load().unwrap().plugin_records;

        assert_eq!(
            records,
            BTreeMap::from([(
                PluginIdentifier("kept".to_owned()),
                PluginRecord {
                    alarm: None,
                    kept: "fine".to_owned(),
                },
            )])
        );
    }

    #[test]
    fn the_record_of_the_catalog_lives_next_to_the_configuration_and_not_in_it() {
        let folder = TemporaryFolder::new("catalog-state");
        let store = folder.store();

        store.save_preferences(&Preferences::default()).unwrap();
        store.save_catalog(&record(7)).unwrap();

        assert_eq!(folder.state(), folder.0.join("nested").join("state.json"));
        assert!(
            !fs::read_to_string(folder.file())
                .unwrap()
                .contains("sequence")
        );
        assert_eq!(store.load().unwrap().catalog, record(7));
    }

    #[test]
    fn a_configuration_brought_from_another_mac_never_changes_the_trust_of_this_one() {
        let folder = TemporaryFolder::new("catalog-brought");
        let store = folder.store();
        store.save_catalog(&record(9)).unwrap();

        folder.write(
            r#"{ "catalog": { "sequence": 2, "digest": "", "revoked": [], "installed": [] } }"#,
        );

        assert_eq!(store.load().unwrap().catalog, record(9));
        folder.write(
            r#"{ "catalog": { "sequence": 40, "digest": "", "revoked": [], "installed": [] } }"#,
        );
        assert_eq!(store.load().unwrap().catalog, record(9));
    }

    #[test]
    fn loading_moves_the_record_of_an_older_configuration_to_the_state_at_once() {
        let folder = TemporaryFolder::new("catalog-moved");
        folder.write(
            r#"{ "catalog": { "sequence": 6, "digest": "", "revoked": [{ "sha256": "ab", "identifier": "status", "version": "0.1.0", "reason": "withdrawn" }], "installed": [] }, "plugins": {} }"#,
        );
        let store = folder.store();

        let loaded = store.load().unwrap().catalog;

        assert_eq!(loaded.sequence, 6);
        assert_eq!(loaded.revoked.len(), 1);
        let state = folder.document(&folder.state());
        assert_eq!(state["catalog"]["sequence"], 6);
        assert_eq!(state["catalog"]["revoked"][0]["identifier"], "status");
        assert_eq!(folder.document(&folder.file()).get("catalog"), None);
        assert_eq!(store.load().unwrap().catalog, loaded);
    }

    #[test]
    fn a_state_without_the_record_takes_it_from_the_configuration() {
        let folder = TemporaryFolder::new("catalog-absent");
        folder.write(r#"{ "catalog": { "sequence": 6 } }"#);
        fs::write(folder.state(), r#"{ "credentials": {} }"#).unwrap();

        assert_eq!(folder.store().load().unwrap().catalog.sequence, 6);
        let state = folder.document(&folder.state());
        assert_eq!(state["catalog"]["sequence"], 6);
        assert_eq!(state["credentials"], serde_json::json!({}));
    }

    #[test]
    fn the_record_of_the_catalog_outlives_a_configuration_that_is_gone() {
        let folder = TemporaryFolder::new("catalog-alone");
        let store = folder.store();
        folder.write("{}");
        store.save_catalog(&record(5)).unwrap();
        fs::remove_file(folder.file()).unwrap();

        let configuration = store.load().unwrap();

        assert!(configuration.is_new);
        assert_eq!(configuration.catalog, record(5));
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_configuration_keeps_the_record_of_the_catalog_on_this_mac() {
        let folder = TemporaryFolder::new("catalog-linked");
        let dotfiles = folder.0.join("dotfiles");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::write(dotfiles.join("configuration.json"), "{}").unwrap();
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(dotfiles.join("configuration.json"), folder.file()).unwrap();

        folder.store().save_catalog(&record(3)).unwrap();

        assert!(folder.state().is_file());
        assert!(!dotfiles.join("state.json").exists());
        assert!(folder.file().is_symlink());
    }

    #[test]
    fn a_catalog_of_the_configuration_that_cannot_be_read_trusts_nothing_and_stops_nothing() {
        let folder = TemporaryFolder::new("catalog-garbled");
        folder.write(r#"{ "catalog": [1, 2], "preferences": { "scheme": "dark" } }"#);

        let loaded = folder.store().load().unwrap();

        assert_eq!(loaded.catalog, CatalogRecord::default());
        assert_eq!(loaded.preferences.scheme, Scheme::Dark);
        assert_eq!(folder.document(&folder.file()).get("catalog"), None);
        assert_eq!(
            folder.store().load().unwrap().catalog,
            CatalogRecord::default()
        );
    }

    #[test]
    fn a_state_that_cannot_be_read_as_json_is_reported() {
        let folder = TemporaryFolder::new("catalog-broken");
        folder.write("{}");
        fs::write(folder.state(), "{ not json").unwrap();

        assert!(folder.store().load().is_err());
    }

    fn record(sequence: u64) -> CatalogRecord {
        CatalogRecord {
            sequence,
            digest: "cd".repeat(32),
            revoked: Vec::new(),
            installed: Vec::new(),
        }
    }

    fn plugin_settings<const COUNT: usize>(
        entries: [(&str, bool); COUNT],
    ) -> BTreeMap<PluginIdentifier, PluginSettings> {
        entries
            .into_iter()
            .map(|(name, is_enabled)| {
                let settings = PluginSettings {
                    is_enabled,
                    is_alerting: false,
                    granted: Access::default(),
                    values: Default::default(),
                    credentials: Default::default(),
                };
                (PluginIdentifier(name.to_owned()), settings)
            })
            .collect()
    }
}
