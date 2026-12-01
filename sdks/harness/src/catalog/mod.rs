mod command;
mod entry;
mod listed;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_application::plugin::PluginDescription;
use serde::{Deserialize, Serialize};

use crate::member::Member;
use crate::module::workspace;
use crate::{LoadedPlugin, Recorded, TemporaryFolder};
pub use entry::Entry;
pub use listed::Listed;

const PLUGINS: &str = "plugins";
const FILE: &str = "index.json";
const README: &str = "README.md";

#[derive(PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    plugins: Vec<Entry>,
}

pub fn write() {
    let text = serde_json::to_string_pretty(&current()).expect("the index could not be written");
    fs::write(file(), format!("{text}\n")).expect("the index could not be written");
}

pub fn check() -> Result<(), String> {
    match written().is_some_and(|catalog| catalog == current()) {
        true => Ok(()),
        false => Err(stale("the plugins")),
    }
}

pub fn check_one(package: &str) -> Result<(), String> {
    let Some((identifier, member)) = plugins()
        .into_iter()
        .find(|(_, member)| member.name == package)
    else {
        return Ok(());
    };
    let current = Entry::of(&member, identifier, &described(&member));
    match written().is_some_and(|catalog| catalog.plugins.contains(&current)) {
        true => Ok(()),
        false => Err(stale(package)),
    }
}

pub fn listed() -> Vec<Listed> {
    plugins()
        .into_iter()
        .map(|(identifier, member)| {
            let description = described(&member);
            Listed {
                entry: Entry::of(&member, identifier, &description),
                version: member.version,
                description,
            }
        })
        .collect()
}

fn current() -> Catalog {
    Catalog {
        plugins: plugins()
            .iter()
            .map(|(identifier, member)| Entry::of(member, identifier.clone(), &described(member)))
            .collect(),
    }
}

fn described(member: &Member) -> PluginDescription {
    let home = TemporaryFolder::new(&member.name);
    let plugin = LoadedPlugin::start(&member.name, home.path(), Arc::new(Recorded::new([])));
    plugin.description().clone()
}

fn written() -> Option<Catalog> {
    fs::read_to_string(file())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
}

fn stale(what: &str) -> String {
    format!("plugins/{FILE} is out of date for {what}: run bun run index")
}

fn plugins() -> Vec<(String, Member)> {
    let folder = canonical(&workspace().join(PLUGINS));
    let mut plugins: Vec<(String, Member)> = Member::all()
        .into_iter()
        .filter_map(|member| {
            let plugin = canonical(&member.folder());
            let identifier = plugin.file_name()?.to_str()?.to_owned();
            let is_listed =
                plugin.parent() == Some(folder.as_path()) && plugin.join(README).is_file();
            is_listed.then_some((identifier, member))
        })
        .collect();
    plugins.sort_by(|(first, _), (second, _)| first.cmp(second));
    plugins
}

fn file() -> PathBuf {
    workspace().join(PLUGINS).join(FILE)
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
