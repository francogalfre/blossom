use std::collections::BTreeMap;

use super::{
    InstalledPlugin, PluginIdentifier, PluginIntent, PluginReport, PluginSettings, PluginStatus,
    Rejection,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginRegistry {
    pub installed: Vec<InstalledPlugin>,
    pub settings: BTreeMap<PluginIdentifier, PluginSettings>,
    pub rejection: Option<Rejection>,
}

impl PluginRegistry {
    pub fn is_installed(&self, identifier: &PluginIdentifier) -> bool {
        self.installed
            .iter()
            .any(|plugin| &plugin.identifier == identifier)
    }

    pub fn is_enabled(&self, identifier: &PluginIdentifier) -> bool {
        self.settings
            .get(identifier)
            .is_some_and(|settings| settings.is_enabled)
    }

    pub fn record(&mut self, report: PluginReport) {
        match report {
            PluginReport::Found(identifiers) => {
                self.settings
                    .retain(|identifier, _| identifiers.contains(identifier));
                self.installed = identifiers
                    .into_iter()
                    .map(|identifier| InstalledPlugin {
                        identifier,
                        status: PluginStatus::Loading,
                    })
                    .collect();
                self.installed
                    .sort_by(|one, other| one.identifier.cmp(&other.identifier));
            }
            PluginReport::Described {
                identifier,
                outcome,
            } => {
                let plugin = self.installed.iter_mut().find(|plugin| {
                    plugin.identifier == identifier && plugin.status == PluginStatus::Loading
                });
                if let Some(plugin) = plugin {
                    plugin.status = match outcome {
                        Ok(description) => PluginStatus::Loaded(description),
                        Err(failure) => PluginStatus::Failed(failure),
                    };
                }
            }
            PluginReport::Installed {
                identifier,
                description,
            } => {
                self.installed
                    .retain(|plugin| plugin.identifier != identifier);
                self.installed.push(InstalledPlugin {
                    identifier: identifier.clone(),
                    status: PluginStatus::Loaded(description),
                });
                self.installed
                    .sort_by(|one, other| one.identifier.cmp(&other.identifier));
                self.settings
                    .insert(identifier, PluginSettings { is_enabled: true });
                self.rejection = None;
            }
            PluginReport::Rejected(rejection) => self.rejection = Some(rejection),
        }
    }

    pub fn manage(&mut self, intent: PluginIntent) {
        match intent {
            PluginIntent::Enable(identifier) => self.turn(identifier, true),
            PluginIntent::Disable(identifier) => self.turn(identifier, false),
            PluginIntent::Install(_) => self.rejection = None,
            PluginIntent::Remove(identifier) => {
                self.installed
                    .retain(|plugin| plugin.identifier != identifier);
                self.settings.remove(&identifier);
            }
        }
    }

    fn turn(&mut self, identifier: PluginIdentifier, is_enabled: bool) {
        if self.is_installed(&identifier) {
            self.settings.entry(identifier).or_default().is_enabled = is_enabled;
        }
    }
}
