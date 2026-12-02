use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use super::{
    Access, Answer, FolderName, PanelContent, PluginIdentifier, PluginIntent, PluginRegistry,
    PluginReport, Question, Situation,
};
use crate::catalog::{CatalogEntry, CatalogReport};
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::CommandBar;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginTask {
    Install(PathBuf),
    Admit {
        entry: Box<CatalogEntry>,
        module: Arc<[u8]>,
    },
    Remove(PluginIdentifier),
    Unload {
        identifier: PluginIdentifier,
        generation: u64,
    },
    Ask {
        identifier: PluginIdentifier,
        generation: u64,
        question: Question,
        access: Access,
        situation: Situation,
    },
    Arm {
        identifier: PluginIdentifier,
        at: Option<u64>,
    },
    Choose {
        identifier: PluginIdentifier,
        generation: u64,
        folder: FolderName,
        path: PathBuf,
    },
    ForgetCredential {
        identifier: PluginIdentifier,
        host: String,
    },
}

pub fn tasks(
    previous_state: &NotchState,
    event: &Event,
    current_state: &NotchState,
) -> Vec<PluginTask> {
    let previous = &previous_state.plugins;
    let current = &current_state.plugins;
    let mut tasks = match event {
        Event::IntentReceived(Intent::ManagePlugin(intent)) => asked_by(intent, previous, current),
        Event::IntentReceived(Intent::RunCommand(command))
            if CommandBar::offers(previous_state, command) =>
        {
            command
                .plugin_intent()
                .map_or_else(Vec::new, |intent| asked_by(&intent, previous, current))
        }
        Event::PluginReported(report) => caused_by(report, previous, current),
        Event::CatalogReported(CatalogReport::Downloaded {
            entry,
            outcome: Ok(module),
        }) if current_state.catalog.is_awaiting(entry) => vec![PluginTask::Admit {
            entry: entry.clone(),
            module: Arc::clone(module),
        }],
        Event::CatalogReported(CatalogReport::Read(_)) => previous
            .installed
            .iter()
            .filter(|plugin| {
                previous.is_enabled(&plugin.identifier) && !current.is_enabled(&plugin.identifier)
            })
            .map(|plugin| unload(current, &plugin.identifier))
            .collect(),
        _ => Vec::new(),
    };
    tasks.extend(forgotten_credentials(previous, current));
    tasks.extend(rearmed(previous, current));
    tasks.extend(
        current
            .installed
            .iter()
            .filter(|plugin| {
                plugin.is_indicator_fresh && !previous.is_indicator_fresh(&plugin.identifier)
            })
            .map(|plugin| ask(current, &plugin.identifier, Question::Indicator)),
    );
    tasks
}

fn asked_by(
    intent: &PluginIntent,
    previous: &PluginRegistry,
    current: &PluginRegistry,
) -> Vec<PluginTask> {
    match intent {
        PluginIntent::Install(module) => vec![PluginTask::Install(module.clone())],
        PluginIntent::Remove(identifier) if previous.is_installed(identifier) => {
            vec![PluginTask::Remove(identifier.clone())]
        }
        PluginIntent::Disable(identifier) if previous.is_enabled(identifier) => {
            vec![unload(current, identifier)]
        }
        PluginIntent::ChooseFolder {
            plugin,
            folder,
            path,
        } if previous.asks_for_folder(plugin, folder) => vec![PluginTask::Choose {
            identifier: plugin.clone(),
            generation: current.generation_of(plugin),
            folder: folder.clone(),
            path: path.clone(),
        }],
        PluginIntent::ForgetFolder { plugin, folder }
            if previous.access(plugin).folders.contains_key(folder) =>
        {
            vec![unload(current, plugin)]
        }
        PluginIntent::ForgetCredential { plugin, host }
            if previous.access(plugin).credentials.contains_key(host) =>
        {
            vec![unload(current, plugin)]
        }
        PluginIntent::Grant { plugin, .. } | PluginIntent::Revoke { plugin, .. }
            if previous.is_installed(plugin) =>
        {
            vec![unload(current, plugin)]
        }
        PluginIntent::RunCommand { plugin, command } if current.offers(plugin, command) => {
            vec![ask(current, plugin, Question::Command(command.clone()))]
        }
        PluginIntent::OpenPanel(identifier) if is_loading_the_panel_of(current, identifier) => {
            vec![ask(current, identifier, Question::Panel)]
        }
        _ => Vec::new(),
    }
}

fn caused_by(
    report: &PluginReport,
    previous: &PluginRegistry,
    current: &PluginRegistry,
) -> Vec<PluginTask> {
    match report {
        PluginReport::Installed { identifier, .. } | PluginReport::Admitted { identifier, .. }
            if previous.is_installed(identifier) =>
        {
            vec![unload(current, identifier)]
        }
        PluginReport::Chosen {
            identifier,
            outcome: Ok(_),
            ..
        }
        | PluginReport::CredentialKept {
            identifier,
            is_kept: true,
            ..
        } if previous.generation_of(identifier) != current.generation_of(identifier) => {
            vec![unload(current, identifier)]
        }
        PluginReport::CredentialKept {
            identifier,
            host,
            is_kept: true,
        } if !current
            .settings
            .get(identifier)
            .is_some_and(|settings| settings.credentials.contains(host)) =>
        {
            vec![PluginTask::ForgetCredential {
                identifier: identifier.clone(),
                host: host.clone(),
            }]
        }
        PluginReport::Due { identifier, .. }
            if current.waking(identifier).is_some()
                && current.waking(identifier) != previous.waking(identifier) =>
        {
            vec![ask(current, identifier, Question::Wake)]
        }
        PluginReport::Answered {
            identifier,
            generation,
            outcome: Ok(Answer::Command(None)),
            ..
        } if *generation == current.generation_of(identifier)
            && current.shows_the_panel_of(identifier)
            && current.has_a_panel(identifier) =>
        {
            vec![ask(current, identifier, Question::Panel)]
        }
        _ => Vec::new(),
    }
}

fn forgotten_credentials(previous: &PluginRegistry, current: &PluginRegistry) -> Vec<PluginTask> {
    previous
        .settings
        .iter()
        .flat_map(|(identifier, settings)| {
            settings.credentials.iter().filter_map(move |host| {
                let is_still_kept = current
                    .settings
                    .get(identifier)
                    .is_some_and(|settings| settings.credentials.contains(host));
                (!is_still_kept).then(|| PluginTask::ForgetCredential {
                    identifier: identifier.clone(),
                    host: host.clone(),
                })
            })
        })
        .collect()
}

fn rearmed(previous: &PluginRegistry, current: &PluginRegistry) -> Vec<PluginTask> {
    let was_armed = previous.armed();
    let is_armed = current.armed();
    was_armed
        .keys()
        .chain(is_armed.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|identifier| was_armed.get(*identifier) != is_armed.get(*identifier))
        .map(|identifier| PluginTask::Arm {
            identifier: identifier.clone(),
            at: is_armed.get(identifier).copied(),
        })
        .collect()
}

fn is_loading_the_panel_of(registry: &PluginRegistry, identifier: &PluginIdentifier) -> bool {
    registry
        .panel
        .as_ref()
        .is_some_and(|open| &open.plugin == identifier && open.content == PanelContent::Loading)
}

fn unload(registry: &PluginRegistry, identifier: &PluginIdentifier) -> PluginTask {
    PluginTask::Unload {
        identifier: identifier.clone(),
        generation: registry.generation_of(identifier),
    }
}

fn ask(registry: &PluginRegistry, identifier: &PluginIdentifier, question: Question) -> PluginTask {
    PluginTask::Ask {
        identifier: identifier.clone(),
        generation: registry.generation_of(identifier),
        question,
        access: registry.access(identifier),
        situation: registry.situation(identifier),
    }
}
