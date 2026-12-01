use std::collections::BTreeMap;

use blossom_plugin::{MAXIMUM_TEXT_LENGTH, Refusal, Row, files, text};

use crate::dependency::Dependency;
use crate::lookup::Lookup;
use crate::stop::Stop;

pub(crate) const PACKAGE: &str = "~/.config/blossom/outdated/package.json";
const LOOKUPS_IN_ONE_CALL: usize = 3;

pub(crate) struct Look {
    pub(crate) dependencies: Vec<Dependency>,
    pub(crate) stop: Option<Stop>,
}

impl Look {
    pub(crate) fn of(latest: &mut BTreeMap<String, Lookup>) -> Result<Self, Refusal> {
        let package = files::read_text(PACKAGE)?;
        let mut look = Self {
            dependencies: Dependency::all_of(&package)?,
            stop: None,
        };
        let unknown: Vec<String> = look
            .waiting(latest)
            .take(LOOKUPS_IN_ONE_CALL)
            .map(|dependency| dependency.name.clone())
            .collect();
        for name in unknown {
            match Lookup::of(&name) {
                Ok(lookup) => {
                    latest.insert(name, lookup);
                }
                Err(stop) => {
                    look.stop = Some(stop);
                    break;
                }
            }
        }
        Ok(look)
    }

    pub(crate) fn is_granted_the_network(&self) -> bool {
        !matches!(self.stop, Some(Stop::NotGranted))
    }

    pub(crate) fn behind<'look>(
        &'look self,
        latest: &'look BTreeMap<String, Lookup>,
    ) -> impl Iterator<Item = (&'look Dependency, &'look str)> {
        self.dependencies.iter().filter_map(|dependency| {
            match (dependency.major, latest.get(&dependency.name)) {
                (Some(wanted), Some(Lookup::Found { version, major })) if *major > wanted => {
                    Some((dependency, version.as_str()))
                }
                _ => None,
            }
        })
    }

    pub(crate) fn waiting<'look>(
        &'look self,
        latest: &'look BTreeMap<String, Lookup>,
    ) -> impl Iterator<Item = &'look Dependency> {
        self.dependencies.iter().filter(|dependency| {
            dependency.can_be_checked() && !latest.contains_key(&dependency.name)
        })
    }

    pub(crate) fn unknown(&self, latest: &BTreeMap<String, Lookup>) -> usize {
        self.dependencies
            .iter()
            .filter(|dependency| matches!(latest.get(&dependency.name), Some(Lookup::Unknown)))
            .count()
    }

    pub(crate) fn checkable(&self) -> usize {
        self.dependencies
            .iter()
            .filter(|dependency| dependency.can_be_checked())
            .count()
    }
}

pub(crate) fn row(dependency: &Dependency, version: &str) -> Row {
    Row {
        title: dependency.name.chars().take(MAXIMUM_TEXT_LENGTH).collect(),
        subtitle: text::line(&format!("Wants {}", dependency.wanted), MAXIMUM_TEXT_LENGTH),
        value: Some(format!("Latest {version}")),
        status: None,
    }
}
