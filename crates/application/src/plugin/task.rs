use std::path::PathBuf;

use super::{PluginIdentifier, PluginIntent, PluginRegistry};
use crate::event::Event;
use crate::intent::Intent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginTask {
    Install(PathBuf),
    Remove(PluginIdentifier),
}

pub fn tasks(previous: &PluginRegistry, event: &Event) -> Vec<PluginTask> {
    match event {
        Event::IntentReceived(Intent::ManagePlugin(PluginIntent::Install(module))) => {
            vec![PluginTask::Install(module.clone())]
        }
        Event::IntentReceived(Intent::ManagePlugin(PluginIntent::Remove(identifier)))
            if previous.is_installed(identifier) =>
        {
            vec![PluginTask::Remove(identifier.clone())]
        }
        _ => Vec::new(),
    }
}
