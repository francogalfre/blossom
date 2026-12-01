mod entry;
mod listed;

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::module::workspace;
use crate::workspace::Member;
use entry::Entry;

const PLUGINS: &str = "plugins";
const FILE: &str = "index.json";
const README: &str = "README.md";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Catalog {
    plugins: Vec<Entry>,
}

pub fn write() {
    let catalog = Catalog {
        plugins: plugins()
            .iter()
            .map(|(identifier, member)| Entry::of(member, identifier.clone()))
            .collect(),
    };
    let text = serde_json::to_string_pretty(&catalog).expect("the index could not be written");
    fs::write(file(), format!("{text}\n")).expect("the index could not be written");
}

pub fn check(package: &str) -> Result<(), String> {
    let Some((identifier, member)) = plugins()
        .into_iter()
        .find(|(_, member)| member.name == package)
    else {
        return Ok(());
    };
    let current = Entry::of(&member, identifier);
    let written: Option<Catalog> = fs::read_to_string(file())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    let is_current = written.is_some_and(|catalog| catalog.plugins.contains(&current));
    match is_current {
        true => Ok(()),
        false => Err(format!(
            "plugins/{FILE} does not say what {package} is now: run bun run index"
        )),
    }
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
