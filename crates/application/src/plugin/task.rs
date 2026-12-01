use std::path::PathBuf;

use super::{
    Answer, PanelContent, PluginIdentifier, PluginIntent, PluginRegistry, PluginReport, Question,
};
use crate::event::Event;
use crate::intent::Intent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginTask {
    Install(PathBuf),
    Remove(PluginIdentifier),
    Unload(PluginIdentifier),
    Ask {
        identifier: PluginIdentifier,
        question: Question,
    },
}

pub fn tasks(
    previous: &PluginRegistry,
    event: &Event,
    current: &PluginRegistry,
) -> Vec<PluginTask> {
    let mut tasks = match event {
        Event::IntentReceived(Intent::ManagePlugin(intent)) => asked_by(intent, previous, current),
        Event::PluginReported(report) => caused_by(report, previous, current),
        _ => Vec::new(),
    };
    tasks.extend(
        current
            .installed
            .iter()
            .filter(|plugin| {
                plugin.is_indicator_fresh && !previous.is_indicator_fresh(&plugin.identifier)
            })
            .map(|plugin| PluginTask::Ask {
                identifier: plugin.identifier.clone(),
                question: Question::Indicator,
            }),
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
            vec![PluginTask::Unload(identifier.clone())]
        }
        PluginIntent::RunCommand { plugin, command } if current.offers(plugin, command) => {
            vec![PluginTask::Ask {
                identifier: plugin.clone(),
                question: Question::Command(command.clone()),
            }]
        }
        PluginIntent::OpenPanel(identifier) if is_loading_the_panel_of(current, identifier) => {
            vec![ask_for_the_panel(identifier)]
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
        PluginReport::Installed { identifier, .. } if previous.is_installed(identifier) => {
            vec![PluginTask::Unload(identifier.clone())]
        }
        PluginReport::Answered {
            identifier,
            outcome: Ok(Answer::Command(None)),
            ..
        } if current.shows_the_panel_of(identifier) && current.has_a_panel(identifier) => {
            vec![ask_for_the_panel(identifier)]
        }
        _ => Vec::new(),
    }
}

fn is_loading_the_panel_of(registry: &PluginRegistry, identifier: &PluginIdentifier) -> bool {
    registry
        .panel
        .as_ref()
        .is_some_and(|open| &open.plugin == identifier && open.content == PanelContent::Loading)
}

fn ask_for_the_panel(identifier: &PluginIdentifier) -> PluginTask {
    PluginTask::Ask {
        identifier: identifier.clone(),
        question: Question::Panel,
    }
}
