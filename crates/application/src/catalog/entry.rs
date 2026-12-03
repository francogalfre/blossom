use std::collections::BTreeSet;

use blossom_domain::logo::Logo;

use crate::plugin::{
    Access, Contributions, Credential, FolderName, PluginDescription, PluginIdentifier, PluginKind,
    SettingKey,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub identifier: PluginIdentifier,
    pub version: String,
    pub kind: PluginKind,
    pub display_name: String,
    pub description: String,
    pub logo: Option<Logo>,
    pub size: u64,
    pub digest: String,
    pub asks: Access,
    pub credentials: Vec<Credential>,
    pub folders: Vec<FolderName>,
    pub settings: Vec<SettingKey>,
    pub hidden: Vec<String>,
    pub asks_for_alerts: Option<bool>,
    pub contributions: Contributions,
    pub has_passed: bool,
}

impl CatalogEntry {
    pub fn admits(&self, described: &PluginDescription) -> Result<(), String> {
        if described.display_name != self.display_name {
            return Err(format!(
                "it calls itself `{}`, and its entry `{}`",
                described.display_name, self.display_name
            ));
        }
        for (role, asked, listed) in [
            ("host", &described.asks.hosts, &self.asks.hosts),
            ("host it sends to", &described.asks.sends, &self.asks.sends),
            ("path", &described.asks.paths, &self.asks.paths),
            (
                "host it sends a token to",
                &described.asks.sends_with_credential,
                &self.asks.sends_with_credential,
            ),
        ] {
            if let Some(unlisted) = asked.difference(listed).next() {
                return Err(format!(
                    "it asks for the {role} `{unlisted}`, which its entry does not list"
                ));
            }
            if asked != listed {
                return Err(format!(
                    "it asks for fewer of the {role}s than its entry lists"
                ));
            }
        }
        let mut tokens = described.credentials.clone();
        let mut listed_tokens = self.credentials.clone();
        tokens.sort_by(|one, other| one.host.cmp(&other.host));
        listed_tokens.sort_by(|one, other| one.host.cmp(&other.host));
        if tokens != listed_tokens {
            return Err("the tokens it asks for are not those of its entry".to_owned());
        }
        let folders: BTreeSet<&FolderName> = described
            .folders
            .iter()
            .map(|folder| &folder.name)
            .collect();
        if folders != self.folders.iter().collect() {
            return Err("the folders it asks to choose are not those of its entry".to_owned());
        }
        let settings: BTreeSet<&SettingKey> = described
            .settings
            .iter()
            .map(|setting| &setting.key)
            .collect();
        if settings != self.settings.iter().collect() {
            return Err("its settings are not those of its entry".to_owned());
        }
        if self
            .asks_for_alerts
            .is_some_and(|asks_for_alerts| asks_for_alerts != described.asks_for_alerts)
        {
            return Err("whether it asks for alerts is not what its entry says".to_owned());
        }
        if described.contributions != self.contributions {
            return Err("what it contributes is not what its entry says".to_owned());
        }
        Ok(())
    }
}
