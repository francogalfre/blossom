use std::collections::{BTreeMap, BTreeSet};

use super::{
    ALERTS_PER_HOUR, AN_HOUR, Access, AlarmChange, Alert, Answer, Capability, Changes,
    CommandIdentifier, Contributions, FolderName, Grant, GrantHolders, InstalledPlugin, OpenPanel,
    Panel, PanelContent, PluginDescription, PluginFailure, PluginIdentifier, PluginIntent,
    PluginRecord, PluginReport, PluginSettings, PluginStatus, Question, RefusedFolder,
    RefusedSetting, Rejection, Situation, UnkeptCredential, WAKES_PER_HOUR, is_setting_value,
};
use crate::catalog::Revocation;

const UNDECLARED_BUTTON: &str = "a button of its panel names a command it does not declare";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginRegistry {
    pub installed: Vec<InstalledPlugin>,
    pub settings: BTreeMap<PluginIdentifier, PluginSettings>,
    pub records: BTreeMap<PluginIdentifier, PluginRecord>,
    pub rejection: Option<Rejection>,
    pub refused_folder: Option<RefusedFolder>,
    pub refused_setting: Option<RefusedSetting>,
    pub unkept_credential: Option<UnkeptCredential>,
    pub panel: Option<OpenPanel>,
    pub command_panel: Option<PluginIdentifier>,
    pub indicator_round: u64,
    pub last_generation: u64,
    pub revoked: Vec<Revocation>,
}

impl PluginRegistry {
    pub fn is_installed(&self, identifier: &PluginIdentifier) -> bool {
        self.plugin(identifier).is_some()
    }

    pub fn is_enabled(&self, identifier: &PluginIdentifier) -> bool {
        self.settings
            .get(identifier)
            .is_some_and(|settings| settings.is_enabled)
    }

    pub fn is_indicator_fresh(&self, identifier: &PluginIdentifier) -> bool {
        self.plugin(identifier)
            .is_some_and(|plugin| plugin.is_indicator_fresh)
    }

    pub fn is_revoked(&self, digest: &str) -> bool {
        self.revoked
            .iter()
            .any(|revocation| revocation.digest == digest)
    }

    pub fn revocation(&self, identifier: &PluginIdentifier) -> Option<&Revocation> {
        let digest = &self.description(identifier)?.digest;
        self.revoked
            .iter()
            .find(|revocation| &revocation.digest == digest)
    }

    pub fn revoke(&mut self, revoked: &[Revocation]) {
        for revocation in revoked {
            if !self.is_revoked(&revocation.digest) {
                self.revoked.push(revocation.clone());
            }
        }
        self.withdraw_the_revoked();
    }

    pub fn generation_of(&self, identifier: &PluginIdentifier) -> u64 {
        self.plugin(identifier)
            .map_or(0, |plugin| plugin.generation)
    }

    pub fn offers(&self, identifier: &PluginIdentifier, command: &CommandIdentifier) -> bool {
        self.contributions(identifier).is_some_and(|contributions| {
            contributions
                .commands
                .iter()
                .any(|offered| &offered.identifier == command)
        })
    }

    pub fn access(&self, identifier: &PluginIdentifier) -> Access {
        match (self.description(identifier), self.settings.get(identifier)) {
            (Some(description), Some(settings)) => Access {
                settings: description.values(&settings.values),
                credentials: description.kept(&settings.credentials),
                ..description.allows(&settings.granted)
            },
            (Some(description), None) => Access {
                settings: description.values(&BTreeMap::new()),
                ..Access::default()
            },
            _ => Access::default(),
        }
    }

    pub fn is_alerting(&self, identifier: &PluginIdentifier) -> bool {
        self.description(identifier)
            .is_some_and(|description| description.asks_for_alerts)
            && self
                .settings
                .get(identifier)
                .is_some_and(|settings| settings.is_alerting)
    }

    pub fn waking(&self, identifier: &PluginIdentifier) -> Option<u64> {
        self.plugin(identifier).and_then(|plugin| plugin.waking)
    }

    pub fn armed(&self) -> BTreeMap<PluginIdentifier, u64> {
        self.records
            .iter()
            .filter(|(identifier, _)| {
                self.contributions(identifier).is_some() && self.is_alerting(identifier)
            })
            .filter_map(|(identifier, record)| record.alarm.map(|at| (identifier.clone(), at)))
            .collect()
    }

    pub fn situation(&self, identifier: &PluginIdentifier) -> Situation {
        Situation {
            contract_version: self
                .description(identifier)
                .map_or(0, |description| description.contract_version),
            is_alerting: self.is_alerting(identifier),
            kept: self
                .records
                .get(identifier)
                .map(|record| record.kept.clone())
                .unwrap_or_default(),
            links: match (self.description(identifier), self.settings.get(identifier)) {
                (Some(description), Some(settings)) => description.opens(&settings.granted),
                _ => BTreeSet::new(),
            },
        }
    }

    pub fn grants(&self) -> Vec<GrantHolders> {
        let mut holders: BTreeMap<Grant, Vec<&InstalledPlugin>> = BTreeMap::new();
        for plugin in &self.installed {
            let access = self.access(&plugin.identifier);
            let grants = access
                .hosts
                .iter()
                .cloned()
                .map(Grant::Network)
                .chain(access.sends.iter().cloned().map(Grant::Sending))
                .chain(access.credentials.keys().cloned().map(Grant::Token))
                .chain(
                    access
                        .sends_with_credential
                        .iter()
                        .cloned()
                        .map(Grant::SendingWithToken),
                )
                .chain(access.paths.iter().cloned().map(Grant::File))
                .chain(access.folders.values().cloned().map(Grant::Folder))
                .chain(
                    self.is_alerting(&plugin.identifier)
                        .then_some(Grant::Alerts),
                );
            for grant in grants {
                let plugins = holders.entry(grant).or_default();
                if !plugins.contains(&plugin) {
                    plugins.push(plugin);
                }
            }
        }
        holders
            .into_iter()
            .map(|(grant, mut plugins)| {
                plugins.sort_by_cached_key(|plugin| {
                    (
                        self.description(&plugin.identifier)
                            .map(|description| description.display_name.to_lowercase()),
                        plugin.identifier.clone(),
                    )
                });
                GrantHolders {
                    grant,
                    plugins: plugins
                        .into_iter()
                        .map(|plugin| plugin.identifier.clone())
                        .collect(),
                }
            })
            .collect()
    }

    pub fn declares_credential(&self, identifier: &PluginIdentifier, host: &str) -> bool {
        self.description(identifier)
            .is_some_and(|description| description.declares_credential(host))
    }

    pub fn asks_for_folder(&self, identifier: &PluginIdentifier, folder: &FolderName) -> bool {
        self.description(identifier)
            .is_some_and(|description| description.asks_for_folder(folder))
    }

    pub fn description(&self, identifier: &PluginIdentifier) -> Option<&PluginDescription> {
        match &self.plugin(identifier)?.status {
            PluginStatus::Loaded(description) => Some(description),
            PluginStatus::Loading | PluginStatus::Failed(_) => None,
        }
    }

    pub fn has_a_panel(&self, identifier: &PluginIdentifier) -> bool {
        self.contributions(identifier)
            .is_some_and(|contributions| contributions.has_panel)
    }

    pub fn shows_the_panel_of(&self, identifier: &PluginIdentifier) -> bool {
        self.panel
            .as_ref()
            .is_some_and(|open| &open.plugin == identifier)
    }

    pub fn record(&mut self, report: PluginReport) -> Option<(PluginIdentifier, Alert)> {
        match report {
            PluginReport::Found(identifiers) => {
                for settings in self
                    .settings
                    .iter_mut()
                    .filter(|(identifier, _)| !identifiers.contains(identifier))
                    .map(|(_, settings)| settings)
                {
                    *settings = settings.of_a_removed_plugin();
                }
                self.records
                    .retain(|identifier, _| identifiers.contains(identifier));
                self.installed = identifiers
                    .into_iter()
                    .map(|identifier| InstalledPlugin::new(identifier, PluginStatus::Loading))
                    .collect();
                self.installed
                    .sort_by(|one, other| one.identifier.cmp(&other.identifier));
                for plugin in &mut self.installed {
                    self.last_generation += 1;
                    plugin.generation = self.last_generation;
                }
                self.panel = None;
                self.command_panel = None;
            }
            PluginReport::Described {
                identifier,
                outcome,
            } => {
                let is_loading = self
                    .plugin(&identifier)
                    .is_some_and(|plugin| plugin.status == PluginStatus::Loading);
                if is_loading {
                    let status = match outcome {
                        Ok(description) => {
                            if let Some(settings) = self.settings.get_mut(&identifier) {
                                settings.granted = description.allows(&settings.granted);
                                settings.values.retain(|key, _| description.declares(key));
                                settings
                                    .credentials
                                    .retain(|host| description.declares_credential(host));
                                settings.is_alerting &= description.asks_for_alerts;
                            }
                            PluginStatus::Loaded(Box::new(description))
                        }
                        Err(failure) => PluginStatus::Failed(failure),
                    };
                    self.place(InstalledPlugin::new(identifier, status));
                    self.withdraw_the_revoked();
                }
            }
            PluginReport::Installed {
                identifier,
                description,
            } => {
                let settings = match self.kept_settings_of(&identifier, &description) {
                    Some(kept) => kept,
                    None => PluginSettings {
                        is_enabled: true,
                        ..PluginSettings::default()
                    },
                };
                self.settings.insert(identifier.clone(), settings);
                self.records.remove(&identifier);
                self.place(InstalledPlugin::new(
                    identifier,
                    PluginStatus::Loaded(Box::new(description)),
                ));
                self.rejection = None;
                self.withdraw_the_revoked();
            }
            PluginReport::Admitted {
                identifier,
                description,
            } => {
                let settings = self
                    .kept_settings_of(&identifier, &description)
                    .unwrap_or_default();
                self.settings.insert(identifier.clone(), settings);
                self.records.remove(&identifier);
                self.place(InstalledPlugin::new(
                    identifier,
                    PluginStatus::Loaded(Box::new(description)),
                ));
                self.rejection = None;
                self.withdraw_the_revoked();
            }
            PluginReport::Rejected(rejection) | PluginReport::Unadmitted(rejection) => {
                self.rejection = Some(rejection);
            }
            PluginReport::CredentialKept {
                identifier,
                host,
                is_kept,
            } => {
                if is_kept && self.declares_credential(&identifier, &host) {
                    self.unkept_credential = None;
                    self.renew(&identifier);
                    self.make_stale(&identifier);
                    self.settings
                        .entry(identifier)
                        .or_default()
                        .credentials
                        .insert(host);
                } else {
                    self.unkept_credential = Some(UnkeptCredential {
                        plugin: identifier,
                        host,
                    });
                }
            }
            PluginReport::Chosen {
                identifier,
                generation,
                folder,
                outcome,
            } => {
                let is_current = generation == self.generation_of(&identifier);
                if is_current && self.asks_for_folder(&identifier, &folder) {
                    match outcome {
                        Ok(path) => {
                            self.renew(&identifier);
                            self.make_stale(&identifier);
                            self.settings
                                .entry(identifier)
                                .or_default()
                                .granted
                                .folders
                                .insert(folder, path);
                        }
                        Err(refusal) => {
                            self.refused_folder = Some(RefusedFolder {
                                plugin: identifier,
                                folder,
                                refusal,
                            });
                        }
                    }
                }
            }
            PluginReport::Answered {
                identifier,
                generation,
                question,
                outcome,
                changes,
            } => {
                let is_current = generation == self.generation_of(&identifier);
                if is_current && self.contributions(&identifier).is_some() {
                    match outcome.and_then(|answer| self.checked(&identifier, answer)) {
                        Ok(answer) => {
                            self.change(&identifier, changes);
                            return self.keep(&identifier, answer);
                        }
                        Err(failure) => self.fail(&identifier, &question, failure),
                    }
                }
            }
            PluginReport::Due {
                identifier,
                at,
                moment,
            } => {
                if self.armed().get(&identifier) == Some(&at) {
                    self.wake(&identifier, at, moment);
                }
            }
        }
        None
    }

    pub fn manage(&mut self, intent: PluginIntent) {
        match intent {
            PluginIntent::Enable(identifier) => {
                if self.revocation(&identifier).is_none() {
                    self.turn(identifier, true);
                }
            }
            PluginIntent::Disable(identifier) => {
                self.forget_the_answers_of(&identifier);
                self.turn(identifier, false);
            }
            PluginIntent::Install(_) => self.rejection = None,
            PluginIntent::Remove(identifier) => {
                self.forget_the_answers_of(&identifier);
                self.records.remove(&identifier);
                if self
                    .refused_folder
                    .as_ref()
                    .is_some_and(|refused| refused.plugin == identifier)
                {
                    self.refused_folder = None;
                }
                if self
                    .refused_setting
                    .as_ref()
                    .is_some_and(|refused| refused.plugin == identifier)
                {
                    self.refused_setting = None;
                }
                if self
                    .unkept_credential
                    .as_ref()
                    .is_some_and(|unkept| unkept.plugin == identifier)
                {
                    self.unkept_credential = None;
                }
                self.installed
                    .retain(|plugin| plugin.identifier != identifier);
                if let Some(settings) = self.settings.get_mut(&identifier) {
                    *settings = settings.of_a_removed_plugin();
                }
            }
            PluginIntent::RunCommand { plugin, command } => {
                if self.offers(&plugin, &command) {
                    self.make_stale(&plugin);
                    self.command_panel = Some(plugin);
                }
            }
            PluginIntent::OpenPanel(identifier) => {
                self.command_panel = None;
                if self.has_a_panel(&identifier) {
                    self.panel = Some(OpenPanel {
                        plugin: identifier,
                        content: PanelContent::Loading,
                    });
                }
            }
            PluginIntent::ChooseFolder { .. } => self.refused_folder = None,
            PluginIntent::ForgetFolder { plugin, folder } => {
                self.refused_folder = None;
                let was_chosen = self
                    .settings
                    .get_mut(&plugin)
                    .is_some_and(|settings| settings.granted.folders.remove(&folder).is_some());
                if was_chosen {
                    self.renew(&plugin);
                    self.make_stale(&plugin);
                    if let Some(forgotten) = self.plugin_mut(&plugin) {
                        forgotten.indicator = None;
                    }
                }
            }
            PluginIntent::ForgetCredential { plugin, host } => {
                self.unkept_credential = None;
                let was_kept = self
                    .settings
                    .get_mut(&plugin)
                    .is_some_and(|settings| settings.credentials.remove(&host));
                if was_kept {
                    self.renew(&plugin);
                    self.make_stale(&plugin);
                    if let Some(forgotten) = self.plugin_mut(&plugin) {
                        forgotten.indicator = None;
                    }
                }
            }
            PluginIntent::ChangeSetting { plugin, key, value } => {
                self.refused_setting = None;
                let is_declared = self
                    .description(&plugin)
                    .is_some_and(|description| description.declares(&key));
                if !is_declared {
                    return;
                }
                if !is_setting_value(&value) {
                    self.refused_setting = Some(RefusedSetting { plugin, key });
                    return;
                }
                let values = &mut self.settings.entry(plugin.clone()).or_default().values;
                let kept = (!value.trim().is_empty()).then_some(value);
                if values.get(&key) == kept.as_ref() {
                    return;
                }
                match kept {
                    Some(value) => values.insert(key, value),
                    None => values.remove(&key),
                };
                self.make_stale(&plugin);
            }
            PluginIntent::ClosePanel => {
                self.panel = None;
                self.command_panel = None;
            }
            PluginIntent::Grant {
                plugin,
                capability: Capability::Alerts,
            } => {
                let asks_for_alerts = self
                    .description(&plugin)
                    .is_some_and(|description| description.asks_for_alerts);
                if asks_for_alerts {
                    self.renew(&plugin);
                    self.make_stale(&plugin);
                    self.settings.entry(plugin).or_default().is_alerting = true;
                }
            }
            PluginIntent::Grant { plugin, capability } => {
                let asked = self.plugin(&plugin).and_then(InstalledPlugin::asks);
                if let Some(asks) = asked.cloned() {
                    self.renew(&plugin);
                    self.make_stale(&plugin);
                    let granted = &mut self.settings.entry(plugin).or_default().granted;
                    granted.set(capability, asks.of(capability).clone());
                    if capability == Capability::Network {
                        granted.sends = asks.sends;
                    }
                }
            }
            PluginIntent::Revoke { plugin, capability } => {
                self.renew(&plugin);
                self.make_stale(&plugin);
                if let Some(revoked) = self.plugin_mut(&plugin) {
                    revoked.indicator = None;
                }
                if let Some(settings) = self.settings.get_mut(&plugin) {
                    settings.is_alerting &= capability != Capability::Alerts;
                    settings.granted.set(capability, Default::default());
                    if capability == Capability::Network {
                        settings.granted.sends.clear();
                    }
                }
            }
        }
    }

    pub fn ask_for_stale_indicators(&mut self) {
        let settings = &self.settings;
        let mut has_asked = false;
        for plugin in &mut self.installed {
            let is_enabled = settings
                .get(&plugin.identifier)
                .is_some_and(|settings| settings.is_enabled);
            let has_indicator = plugin
                .contributions()
                .is_some_and(|contributions| contributions.has_indicator);
            if is_enabled && has_indicator && !plugin.is_indicator_fresh {
                plugin.is_indicator_fresh = true;
                has_asked = true;
            }
        }
        if has_asked {
            self.indicator_round += 1;
        }
    }

    pub fn age_indicators(&mut self, round: u64) {
        if round == self.indicator_round {
            for plugin in &mut self.installed {
                plugin.is_indicator_fresh = false;
            }
        }
    }

    fn plugin(&self, identifier: &PluginIdentifier) -> Option<&InstalledPlugin> {
        self.installed
            .iter()
            .find(|plugin| &plugin.identifier == identifier)
    }

    fn plugin_mut(&mut self, identifier: &PluginIdentifier) -> Option<&mut InstalledPlugin> {
        self.installed
            .iter_mut()
            .find(|plugin| &plugin.identifier == identifier)
    }

    fn contributions(&self, identifier: &PluginIdentifier) -> Option<&Contributions> {
        self.plugin(identifier)
            .filter(|_| self.is_enabled(identifier))
            .and_then(InstalledPlugin::contributions)
    }

    fn place(&mut self, plugin: InstalledPlugin) {
        let identifier = plugin.identifier.clone();
        self.forget_the_answers_of(&identifier);
        self.installed
            .retain(|known| known.identifier != plugin.identifier);
        self.installed.push(plugin);
        self.installed
            .sort_by(|one, other| one.identifier.cmp(&other.identifier));
        self.renew(&identifier);
    }

    fn change(&mut self, identifier: &PluginIdentifier, changes: Changes) {
        let record = self.records.entry(identifier.clone()).or_default();
        match changes.alarm {
            Some(AlarmChange::Set(at)) => record.alarm = Some(at),
            Some(AlarmChange::Cleared) => record.alarm = None,
            None => {}
        }
        if let Some(kept) = changes.kept {
            record.kept = kept;
        }
        if record.is_empty() {
            self.records.remove(identifier);
        }
    }

    fn wake(&mut self, identifier: &PluginIdentifier, at: u64, moment: u64) {
        let Some(plugin) = self.plugin_mut(identifier) else {
            return;
        };
        plugin
            .wakes
            .retain(|woken| woken.saturating_add(AN_HOUR) > moment);
        let postponed = match plugin.wakes.first() {
            Some(oldest) if plugin.wakes.len() >= WAKES_PER_HOUR => {
                Some(oldest.saturating_add(AN_HOUR).max(at))
            }
            _ => {
                plugin.wakes.push(moment);
                plugin.waking = Some(moment);
                plugin.is_indicator_fresh = false;
                None
            }
        };
        self.change(
            identifier,
            Changes {
                alarm: Some(postponed.map_or(AlarmChange::Cleared, AlarmChange::Set)),
                kept: None,
            },
        );
    }

    fn kept_settings_of(
        &self,
        identifier: &PluginIdentifier,
        description: &PluginDescription,
    ) -> Option<PluginSettings> {
        let kept = self
            .settings
            .get(identifier)
            .filter(|_| !self.is_installed(identifier))?;
        let values = kept
            .values
            .iter()
            .filter(|(key, _)| description.declares(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        Some(PluginSettings {
            values,
            ..PluginSettings::default()
        })
    }

    fn turn(&mut self, identifier: PluginIdentifier, is_enabled: bool) {
        if self.is_installed(&identifier) && self.is_enabled(&identifier) != is_enabled {
            self.renew(&identifier);
            self.settings.entry(identifier).or_default().is_enabled = is_enabled;
        }
    }

    fn withdraw_the_revoked(&mut self) {
        let withdrawn: Vec<PluginIdentifier> = self
            .installed
            .iter()
            .map(|plugin| plugin.identifier.clone())
            .filter(|identifier| {
                self.is_enabled(identifier) && self.revocation(identifier).is_some()
            })
            .collect();
        for identifier in withdrawn {
            self.forget_the_answers_of(&identifier);
            self.turn(identifier, false);
        }
    }

    fn renew(&mut self, identifier: &PluginIdentifier) {
        self.last_generation += 1;
        let generation = self.last_generation;
        if let Some(plugin) = self.plugin_mut(identifier) {
            plugin.generation = generation;
        }
    }

    fn make_stale(&mut self, identifier: &PluginIdentifier) {
        if let Some(plugin) = self.plugin_mut(identifier) {
            plugin.is_indicator_fresh = false;
        }
    }

    fn forget_the_answers_of(&mut self, identifier: &PluginIdentifier) {
        if self.shows_the_panel_of(identifier) {
            self.panel = None;
        }
        if self.command_panel.as_ref() == Some(identifier) {
            self.command_panel = None;
        }
        if let Some(plugin) = self.plugin_mut(identifier) {
            plugin.indicator = None;
            plugin.timer = None;
            plugin.waking = None;
            plugin.is_indicator_fresh = false;
            plugin.unavailability = None;
        }
    }

    fn checked(
        &self,
        identifier: &PluginIdentifier,
        answer: Answer,
    ) -> Result<Answer, PluginFailure> {
        let panel = match &answer {
            Answer::Command(Some(panel)) | Answer::Panel(panel) => Some(panel),
            Answer::Indicator(_)
            | Answer::TimedIndicator { .. }
            | Answer::Wake(_)
            | Answer::Command(None) => None,
        };
        let names_only_its_commands = panel
            .into_iter()
            .flat_map(Panel::commands)
            .all(|command| self.offers(identifier, command));
        if names_only_its_commands {
            Ok(answer)
        } else {
            Err(PluginFailure::Invalid(UNDECLARED_BUTTON.to_owned()))
        }
    }

    fn keep(
        &mut self,
        identifier: &PluginIdentifier,
        answer: Answer,
    ) -> Option<(PluginIdentifier, Alert)> {
        let shows_its_panel = self.shows_the_panel_of(identifier);
        let is_alerting = self.is_alerting(identifier);
        let mut raised = None;
        match answer {
            Answer::Indicator(indicator) => {
                if let Some(plugin) = self.plugin_mut(identifier) {
                    plugin.indicator = indicator;
                    plugin.timer = None;
                }
            }
            Answer::TimedIndicator { indicator, timer } => {
                if let Some(plugin) = self.plugin_mut(identifier) {
                    plugin.indicator = Some(indicator);
                    plugin.timer = Some(timer);
                }
            }
            Answer::Wake(alert) => {
                if let Some(plugin) = self.plugin_mut(identifier)
                    && let Some(moment) = plugin.waking.take()
                    && let Some(alert) = alert.filter(|_| is_alerting)
                {
                    plugin
                        .alerts
                        .retain(|alerted| alerted.saturating_add(AN_HOUR) > moment);
                    if plugin.alerts.len() < ALERTS_PER_HOUR {
                        plugin.alerts.push(moment);
                        raised = Some((identifier.clone(), alert));
                    }
                }
            }
            Answer::Command(panel) => {
                let was_awaited = self.command_panel.as_ref() == Some(identifier);
                if let Some(panel) = panel.filter(|_| shows_its_panel || was_awaited) {
                    self.command_panel = None;
                    self.show(identifier, PanelContent::Shown(panel));
                }
            }
            Answer::Panel(panel) => {
                if shows_its_panel {
                    self.show(identifier, PanelContent::Shown(panel));
                }
            }
        }
        if let Some(plugin) = self.plugin_mut(identifier) {
            plugin.unavailability = None;
        }
        raised
    }

    fn fail(&mut self, identifier: &PluginIdentifier, question: &Question, failure: PluginFailure) {
        let leaves_its_panel_without_content =
            matches!(question, Question::Command(_) | Question::Panel)
                && self.shows_the_panel_of(identifier);
        if leaves_its_panel_without_content {
            self.show(identifier, PanelContent::Unavailable);
        }
        if let Some(plugin) = self.plugin_mut(identifier) {
            plugin.indicator = None;
            plugin.timer = None;
            plugin.waking = None;
            plugin.is_indicator_fresh = false;
            plugin.unavailability = Some(failure);
        }
    }

    fn show(&mut self, identifier: &PluginIdentifier, content: PanelContent) {
        self.panel = Some(OpenPanel {
            plugin: identifier.clone(),
            content,
        });
    }
}
