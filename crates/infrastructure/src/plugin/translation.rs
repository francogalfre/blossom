use std::collections::{BTreeMap, BTreeSet};

use blossom_application::plugin::{
    Access, Answer, Block, Button, Command, CommandIdentifier, Contributions, Credential,
    CredentialKind, Folder, FolderName, Indicator, MAXIMUM_SETTING_LENGTH, Panel,
    PluginDescription, PluginFailure, Row, Setting, SettingKey, is_setting_value,
};
use blossom_protocol::plugin::{
    self, CONTRACT_VERSION, MAXIMUM_CODE_LENGTH, MAXIMUM_INDICATOR_LENGTH, MAXIMUM_ITEM_COUNT,
    MAXIMUM_SETTING_COUNT, MAXIMUM_TEXT_LENGTH,
};
use serde::de::DeserializeOwned;

use super::files::is_under_home;
use super::network::LOCAL_HOSTS;
use super::text::{
    MAXIMUM_DETAIL_LENGTH, flattened, is_command_identifier, is_folder_name, is_host_name,
    is_plain_line, is_plain_text,
};
use crate::logo::drawable;

pub(super) fn read(manifest: &[u8]) -> Result<PluginDescription, PluginFailure> {
    let unreadable = |error: serde_json::Error| {
        PluginFailure::Invalid(flattened(
            &format!("its manifest cannot be read: {error}"),
            MAXIMUM_DETAIL_LENGTH,
        ))
    };

    let versioned: plugin::Versioned = serde_json::from_slice(manifest).map_err(unreadable)?;
    if versioned.contract_version != CONTRACT_VERSION {
        return Err(PluginFailure::Incompatible(versioned.contract_version));
    }
    let manifest = serde_json::from_slice(manifest).map_err(unreadable)?;
    describe(manifest).map_err(PluginFailure::Invalid)
}

pub(super) fn indicator(answer: &[u8]) -> Result<Answer, PluginFailure> {
    let indicator: Option<plugin::Indicator> = parsed(answer)?;
    let checked = indicator.map(|indicator| {
        Ok(Indicator {
            label: short_line(indicator.label, "label of the indicator")?,
            value: short_line(indicator.value, "value of the indicator")?,
        })
    });
    checked
        .transpose()
        .map(Answer::Indicator)
        .map_err(PluginFailure::Invalid)
}

pub(super) fn command(answer: &[u8]) -> Result<Answer, PluginFailure> {
    let result: plugin::CommandResult = parsed(answer)?;
    result
        .panel
        .map(described_panel)
        .transpose()
        .map(Answer::Command)
        .map_err(PluginFailure::Invalid)
}

pub(super) fn panel(answer: &[u8]) -> Result<Answer, PluginFailure> {
    described_panel(parsed(answer)?)
        .map(Answer::Panel)
        .map_err(PluginFailure::Invalid)
}

fn parsed<Shape: DeserializeOwned>(answer: &[u8]) -> Result<Shape, PluginFailure> {
    serde_json::from_slice(answer).map_err(|error| {
        PluginFailure::Invalid(flattened(
            &format!("its answer cannot be read: {error}"),
            MAXIMUM_DETAIL_LENGTH,
        ))
    })
}

fn described_panel(panel: plugin::Panel) -> Result<Panel, String> {
    Ok(Panel {
        title: line(panel.title, "title of the panel")?,
        subtitle: panel
            .subtitle
            .map(|subtitle| line(subtitle, "subtitle of the panel"))
            .transpose()?,
        blocks: counted(panel.blocks, "blocks", 0)?
            .into_iter()
            .map(block)
            .collect::<Result<_, _>>()?,
    })
}

fn block(block: plugin::Block) -> Result<Block, String> {
    Ok(match block {
        plugin::Block::Rows { rows } => Block::Rows(
            counted(rows, "rows", 1)?
                .into_iter()
                .map(row)
                .collect::<Result<_, _>>()?,
        ),
        plugin::Block::Chips { chips } => Block::Chips(
            counted(chips, "chips", 1)?
                .into_iter()
                .map(|chip| line(chip.label, "label of a chip"))
                .collect::<Result<_, _>>()?,
        ),
        plugin::Block::Code { text } => {
            if !is_plain_text(&text, MAXIMUM_CODE_LENGTH) {
                return Err(format!(
                    "a code block is not plain text of {MAXIMUM_CODE_LENGTH} characters at most"
                ));
            }
            Block::Code(text)
        }
        plugin::Block::Buttons { buttons } => Block::Buttons(
            counted(buttons, "buttons", 1)?
                .into_iter()
                .map(button)
                .collect::<Result<_, _>>()?,
        ),
    })
}

fn row(row: plugin::Row) -> Result<Row, String> {
    Ok(Row {
        title: line(row.title, "title of a row")?,
        subtitle: row
            .subtitle
            .map(|subtitle| line(subtitle, "subtitle of a row"))
            .transpose()?,
        value: row
            .value
            .map(|value| line(value, "value of a row"))
            .transpose()?,
    })
}

fn button(button: plugin::Button) -> Result<Button, String> {
    Ok(Button {
        label: line(button.label, "label of a button")?,
        command: command_identifier(button.command_identifier)?,
    })
}

fn counted<Item>(items: Vec<Item>, role: &str, minimum: usize) -> Result<Vec<Item>, String> {
    if (minimum..=MAXIMUM_ITEM_COUNT).contains(&items.len()) {
        Ok(items)
    } else {
        Err(format!(
            "it sends {} {role} where between {minimum} and {MAXIMUM_ITEM_COUNT} fit",
            items.len()
        ))
    }
}

fn command_identifier(identifier: String) -> Result<CommandIdentifier, String> {
    if is_command_identifier(&identifier) {
        Ok(CommandIdentifier(identifier))
    } else {
        Err(
            "a command identifier is not lowercase letters, digits, dots, underscores and hyphens, 64 at most"
                .to_owned(),
        )
    }
}

fn short_line(text: String, role: &str) -> Result<String, String> {
    if is_plain_line(&text, MAXIMUM_INDICATOR_LENGTH) {
        Ok(text)
    } else {
        Err(format!(
            "the {role} is not one line of plain text of {MAXIMUM_INDICATOR_LENGTH} characters at most"
        ))
    }
}

fn describe(manifest: plugin::PluginManifest) -> Result<PluginDescription, String> {
    Ok(PluginDescription {
        display_name: line(manifest.display_name, "name of the plugin")?,
        logo: manifest.logo.and_then(drawable),
        digest: String::new(),
        contributions: contributions(manifest.contributions)?,
        folders: folders(
            manifest
                .permissions
                .files
                .as_ref()
                .map_or_else(Vec::new, |files| files.folders.clone()),
        )?,
        credentials: credentials(
            manifest
                .permissions
                .network
                .as_ref()
                .map_or_else(Vec::new, |network| network.credentials.clone()),
        )?,
        asks: asks(manifest.permissions)?,
        settings: settings(manifest.settings)?,
    })
}

fn credentials(declared: Vec<plugin::CredentialPermission>) -> Result<Vec<Credential>, String> {
    let mut credentials: Vec<Credential> = Vec::new();
    for credential in counted(declared, "credentials", 0)? {
        if credentials
            .iter()
            .any(|known| known.host == credential.host)
        {
            return Err(format!(
                "it declares two credentials for `{}`",
                flattened(&credential.host, MAXIMUM_TEXT_LENGTH)
            ));
        }
        credentials.push(Credential {
            host: credential.host,
            kind: match credential.kind {
                plugin::CredentialKind::Bearer => CredentialKind::Bearer,
                plugin::CredentialKind::Token => CredentialKind::Token,
                plugin::CredentialKind::Authorization => CredentialKind::Authorization,
                plugin::CredentialKind::ApiKey => CredentialKind::ApiKey,
            },
        });
    }
    Ok(credentials)
}

fn settings(declared: Vec<plugin::Setting>) -> Result<Vec<Setting>, String> {
    if declared.len() > MAXIMUM_SETTING_COUNT {
        return Err(format!(
            "it declares {} settings where {MAXIMUM_SETTING_COUNT} fit",
            declared.len()
        ));
    }
    let mut settings: Vec<Setting> = Vec::new();
    for setting in declared {
        if !is_folder_name(&setting.key) {
            return Err(format!(
                "it declares a setting `{}`, which is not a lowercase letter and then lowercase letters, digits and hyphens, 32 at most",
                flattened(&setting.key, MAXIMUM_TEXT_LENGTH)
            ));
        }
        let key = SettingKey(setting.key);
        if settings.iter().any(|known| known.key == key) {
            return Err(format!("it declares the setting `{}` twice", key.0));
        }
        let is_a_default = setting.default.is_empty()
            || (is_setting_value(&setting.default)
                && is_plain_line(&setting.default, MAXIMUM_SETTING_LENGTH));
        if !is_a_default {
            return Err(format!(
                "the default of the setting `{}` is not one plain line of {MAXIMUM_SETTING_LENGTH} characters at most",
                key.0
            ));
        }
        settings.push(Setting {
            key,
            title: line(setting.title, "title of a setting")?,
            help: setting
                .help
                .map(|help| line(help, "help of a setting"))
                .transpose()?,
            default: setting.default,
        });
    }
    Ok(settings)
}

fn folders(asked: Vec<plugin::FolderPermission>) -> Result<Vec<Folder>, String> {
    let mut folders: Vec<Folder> = Vec::new();
    for folder in counted(asked, "folders", 0)? {
        if !is_folder_name(&folder.name) {
            return Err(format!(
                "it names a folder `{}`, which is not a lowercase letter and then lowercase letters, digits and hyphens, 32 at most",
                flattened(&folder.name, MAXIMUM_TEXT_LENGTH)
            ));
        }
        let name = FolderName(folder.name);
        if folders.iter().any(|known| known.name == name) {
            return Err(format!("it names the folder `{}` twice", name.0));
        }
        folders.push(Folder {
            name,
            title: line(folder.title, "title of a folder")?,
        });
    }
    Ok(folders)
}

fn asks(permissions: plugin::Permissions) -> Result<Access, String> {
    let (hosts, sends, credentialed, sends_with_credential) =
        permissions
            .network
            .map_or_else(Default::default, |network| {
                (
                    network.hosts,
                    network.sends,
                    network
                        .credentials
                        .into_iter()
                        .map(|credential| credential.host)
                        .collect::<Vec<_>>(),
                    network.sends_with_credential,
                )
            });
    if let Some(host) = credentialed
        .iter()
        .find(|host| !hosts.contains(host) || LOCAL_HOSTS.contains(&host.as_str()))
    {
        return Err(format!(
            "it declares a credential for `{}`, which is not a host it asks for over https",
            flattened(host, MAXIMUM_TEXT_LENGTH)
        ));
    }
    if !credentialed.is_empty()
        && let Some(host) = hosts.iter().find(|host| !credentialed.contains(host))
    {
        return Err(format!(
            "it asks for `{}` beside a host it keeps a credential for, where an answer that carries the credential could be sent on",
            flattened(host, MAXIMUM_TEXT_LENGTH)
        ));
    }
    if let Some(host) = sends_with_credential
        .iter()
        .find(|host| !sends.contains(host) || !credentialed.contains(host))
    {
        return Err(format!(
            "it sends with a credential to `{}`, which it does not send to with a declared credential",
            flattened(host, MAXIMUM_TEXT_LENGTH)
        ));
    }
    if let Some(host) = sends.iter().find(|host| !hosts.contains(host)) {
        return Err(format!(
            "it sends to the host `{}`, which it does not ask for",
            flattened(host, MAXIMUM_TEXT_LENGTH)
        ));
    }
    if let Some(host) = sends
        .iter()
        .find(|host| LOCAL_HOSTS.contains(&host.as_str()))
    {
        return Err(format!(
            "it sends to `{host}`, and a plugin may only read from the machine itself"
        ));
    }
    let paths = permissions.files.map_or_else(Vec::new, |files| files.paths);
    if let Some(host) = hosts.iter().find(|host| !is_host_name(host)) {
        return Err(format!(
            "it asks for the host `{}`, which is not the plain name of one",
            flattened(host, MAXIMUM_TEXT_LENGTH)
        ));
    }
    let is_a_path =
        |path: &&String| is_plain_line(path, MAXIMUM_TEXT_LENGTH) && is_under_home(path);
    if let Some(path) = paths.iter().find(|path| !is_a_path(path)) {
        return Err(format!(
            "it asks for the path `{}`, which is not a path under the home folder written as `~/`",
            flattened(path, MAXIMUM_TEXT_LENGTH)
        ));
    }
    Ok(Access {
        hosts: scope(hosts, "hosts")?,
        sends: scope(sends, "hosts it sends to")?,
        paths: scope(paths, "paths")?,
        folders: BTreeMap::new(),
        settings: BTreeMap::new(),
        sends_with_credential: scope(sends_with_credential, "hosts it sends to with a credential")?,
        credentials: BTreeMap::new(),
    })
}

fn scope(entries: Vec<String>, role: &str) -> Result<BTreeSet<String>, String> {
    Ok(counted(entries, role, 0)?.into_iter().collect())
}

fn contributions(contributions: plugin::Contributions) -> Result<Contributions, String> {
    let mut commands: Vec<Command> = Vec::new();
    for command in counted(contributions.commands, "commands", 0)? {
        let identifier = command_identifier(command.command_identifier)?;
        if commands.iter().any(|known| known.identifier == identifier) {
            return Err(format!("it declares the command `{}` twice", identifier.0));
        }
        commands.push(Command {
            identifier,
            title: line(command.title, "title of a command")?,
        });
    }
    Ok(Contributions {
        has_indicator: contributions.has_indicator,
        commands,
        has_panel: contributions.has_panel,
    })
}

fn line(text: String, role: &str) -> Result<String, String> {
    if is_plain_line(&text, MAXIMUM_TEXT_LENGTH) {
        Ok(text)
    } else {
        Err(format!(
            "the {role} is not one line of plain text of {MAXIMUM_TEXT_LENGTH} characters at most"
        ))
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::logo::Logo;

    use super::*;

    #[test]
    fn a_manifest_is_described_with_what_it_contributes() {
        let description = described(
            r#"{
                "contractVersion": 1,
                "displayName": "Tally",
                "contributions": {
                    "indicator": true,
                    "commands": [
                        { "commandId": "add", "title": "Add one" },
                        { "commandId": "reset", "title": "Start again" }
                    ],
                    "panel": true
                }
            }"#,
        );

        assert_eq!(
            description,
            Ok(PluginDescription {
                display_name: "Tally".to_owned(),
                logo: None,
                digest: String::new(),
                contributions: Contributions {
                    has_indicator: true,
                    commands: vec![command("add", "Add one"), command("reset", "Start again")],
                    has_panel: true,
                },
                asks: Access::default(),
                folders: Vec::new(),
                settings: Vec::new(),
                credentials: Vec::new(),
            })
        );
    }

    #[test]
    fn a_manifest_is_described_with_the_hosts_and_the_paths_it_asks_for() {
        let description = described(
            r#"{
                "contractVersion": 1,
                "displayName": "Weather",
                "permissions": {
                    "network": { "hosts": ["api.example.com", "localhost"] },
                    "files": { "paths": ["~/.config/weather", "~/Library/Application Support/Weather/place.json"] }
                }
            }"#,
        )
        .unwrap();

        assert_eq!(
            description.asks,
            Access {
                hosts: ["api.example.com".to_owned(), "localhost".to_owned()].into(),
                paths: [
                    "~/.config/weather".to_owned(),
                    "~/Library/Application Support/Weather/place.json".to_owned()
                ]
                .into(),
                folders: Default::default(),
                settings: Default::default(),
                sends: Default::default(),
                sends_with_credential: Default::default(),
                credentials: Default::default(),
            }
        );
    }

    #[test]
    fn a_manifest_declares_settings_of_one_plain_line_within_their_limits() {
        let description = described(
            r#"{
                "contractVersion": 1,
                "displayName": "Releases",
                "settings": [{ "key": "repositories", "title": "Repositories", "help": "owner/name", "default": "anthropics/claude-code" }]
            }"#,
        )
        .unwrap();

        assert_eq!(
            description.settings,
            [Setting {
                key: SettingKey("repositories".to_owned()),
                title: "Repositories".to_owned(),
                help: Some("owner/name".to_owned()),
                default: "anthropics/claude-code".to_owned(),
            }]
        );

        let nine: Vec<String> = (0..9)
            .map(|index| format!(r#"{{"key":"k{index}","title":"T"}}"#))
            .collect();
        for settings in [
            r#"[{"key":"Repositories","title":"R"}]"#.to_owned(),
            r#"[{"key":"../up","title":"R"}]"#.to_owned(),
            r#"[{"key":"twice","title":"A"},{"key":"twice","title":"B"}]"#.to_owned(),
            r#"[{"key":"hidden","title":"Hid\u202eden"}]"#.to_owned(),
            r#"[{"key":"help","title":"H","help":"two\nlines"}]"#.to_owned(),
            r#"[{"key":"default","title":"D","default":"a\u0007b"}]"#.to_owned(),
            format!(
                r#"[{{"key":"long","title":"L","default":"{}"}}]"#,
                "a".repeat(257)
            ),
            format!("[{}]", nine.join(",")),
        ] {
            let manifest = format!(
                r#"{{"contractVersion":1,"displayName":"Releases","settings":{settings}}}"#
            );
            assert!(
                matches!(described(&manifest), Err(PluginFailure::Invalid(_))),
                "{settings}"
            );
        }
    }

    #[test]
    fn a_manifest_names_the_folders_it_needs_the_user_to_choose() {
        let description = described(
            r#"{
                "contractVersion": 1,
                "displayName": "Branch",
                "permissions": {
                    "files": { "folders": [{ "name": "repository", "title": "Repository" }] }
                }
            }"#,
        )
        .unwrap();

        assert_eq!(
            description.folders,
            [Folder {
                name: FolderName("repository".to_owned()),
                title: "Repository".to_owned(),
            }]
        );
        assert_eq!(description.asks, Access::default());

        for folders in [
            r#"[{"name":"Repository","title":"Repository"}]"#,
            r#"[{"name":"../up","title":"Up"}]"#,
            r#"[{"name":"","title":"Nothing"}]"#,
            r#"[{"name":"9lives","title":"Digit"}]"#,
            r#"[{"name":"a.b","title":"Dot"}]"#,
            r#"[{"name":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","title":"Long"}]"#,
            r#"[{"name":"twice","title":"One"},{"name":"twice","title":"Two"}]"#,
            r#"[{"name":"hidden","title":"Hid\u202eden"}]"#,
        ] {
            let manifest = format!(
                r#"{{"contractVersion":1,"displayName":"Branch","permissions":{{"files":{{"folders":{folders}}}}}}}"#
            );
            assert!(
                matches!(described(&manifest), Err(PluginFailure::Invalid(_))),
                "{folders}"
            );
        }
    }

    #[test]
    fn a_manifest_that_asks_for_more_than_a_plain_host_or_a_path_under_home_is_refused() {
        let asking = |permissions: &str| {
            described(&format!(
                r#"{{"contractVersion":1,"displayName":"Weather","permissions":{permissions}}}"#
            ))
        };

        for permissions in [
            r#"{"network":{"hosts":["*.example.com"]}}"#,
            r#"{"network":{"hosts":["*"]}}"#,
            r#"{"network":{"hosts":["https://example.com"]}}"#,
            r#"{"network":{"hosts":["example.com:8080"]}}"#,
            r#"{"network":{"hosts":["Example.com"]}}"#,
            r#"{"network":{"hosts":["api.example.com"],"sends":["other.example.com"]}}"#,
            r#"{"network":{"hosts":["api.example.com"],"sends":["*.example.com"]}}"#,
            r#"{"network":{"hosts":["localhost"],"sends":["localhost"]}}"#,
            r#"{"network":{"hosts":["api.linear.app"],"credentials":[{"host":"other.example.com","kind":"bearer"}]}}"#,
            r#"{"network":{"hosts":["api.linear.app","other.example.com"],"credentials":[{"host":"api.linear.app","kind":"bearer"}]}}"#,
            r#"{"network":{"hosts":["localhost"],"credentials":[{"host":"localhost","kind":"bearer"}]}}"#,
            r#"{"network":{"hosts":["api.linear.app"],"credentials":[{"host":"api.linear.app","kind":"bearer"},{"host":"api.linear.app","kind":"token"}]}}"#,
            r#"{"network":{"hosts":["api.linear.app"],"credentials":[{"host":"api.linear.app","kind":"basic"}]}}"#,
            r#"{"network":{"hosts":["api.linear.app"],"credentials":[{"host":"api.linear.app","kind":"bearer"}],"sendsWithCredential":["api.linear.app"]}}"#,
            r#"{"network":{"hosts":["api.linear.app"],"sends":["api.linear.app"],"sendsWithCredential":["api.linear.app"]}}"#,
            r#"{"network":{"hosts":["127.0.0.1"],"sends":["127.0.0.1"]}}"#,
            r#"{"network":{"hosts":[""]}}"#,
            r#"{"files":{"paths":["/etc/hosts"]}}"#,
            r#"{"files":{"paths":["~"]}}"#,
            r#"{"files":{"paths":["~/"]}}"#,
            r#"{"files":{"paths":["~/../other"]}}"#,
            r#"{"files":{"paths":["~/notes/../../other"]}}"#,
            r#"{"files":{"paths":["notes.txt"]}}"#,
            r#"{"files":{"paths":["~/two\nlines"]}}"#,
        ] {
            assert!(
                matches!(asking(permissions), Err(PluginFailure::Invalid(_))),
                "{permissions}"
            );
        }
        assert_eq!(
            asking("{}").map(|description| description.asks),
            Ok(Access::default())
        );
    }

    #[test]
    fn a_manifest_that_names_no_contribution_contributes_nothing() {
        for manifest in [
            r#"{"contractVersion":1,"displayName":"Quiet"}"#,
            r#"{"contractVersion":1,"displayName":"Quiet","contributions":{}}"#,
        ] {
            assert_eq!(
                described(manifest).map(|description| description.contributions),
                Ok(Contributions::default()),
                "{manifest}"
            );
        }
    }

    #[test]
    fn a_manifest_of_another_version_of_the_contract_is_refused() {
        for version in [0, 2] {
            let refusal = described(&format!(
                r#"{{"contractVersion":{version},"name":"Later","contributions":7}}"#
            ))
            .unwrap_err();

            assert_eq!(refusal, PluginFailure::Incompatible(version));
        }
    }

    #[test]
    fn a_manifest_that_cannot_be_read_says_so_in_one_plain_line() {
        for manifest in [
            r#"{"displayName":"Old"}"#,
            "not a manifest",
            r#"{"contractVersion":1}"#,
            r#"{"contractVersion":1,"displayName":"Tally","contributions":"\u202e\nall"}"#,
        ] {
            let PluginFailure::Invalid(refusal) = described(manifest).unwrap_err() else {
                panic!("{manifest} was not read as an invalid manifest");
            };

            assert!(
                refusal.starts_with("its manifest cannot be read"),
                "{refusal}"
            );
            assert!(
                is_plain_line(&refusal, MAXIMUM_DETAIL_LENGTH),
                "{refusal:?}"
            );
        }
    }

    #[test]
    fn a_name_that_is_not_a_plain_line_is_refused() {
        for name in ["", "two\\nlines", "exe.\\u202efdp", &"a".repeat(129)] {
            let manifest = format!(r#"{{"contractVersion":1,"displayName":"{name}"}}"#);

            assert!(described(&manifest).is_err(), "{name:?}");
        }
    }

    #[test]
    fn a_command_declared_twice_is_refused() {
        let refusal = described(&with_commands(
            r#"{"commandId":"add","title":"Add one"},{"commandId":"add","title":"Add two"}"#,
        ))
        .unwrap_err();

        assert!(
            matches!(&refusal, PluginFailure::Invalid(reason) if reason.contains("`add` twice")),
            "{refusal:?}"
        );
    }

    #[test]
    fn a_command_without_a_plain_identifier_or_title_is_refused() {
        for command in [
            r#"{"commandId":"","title":"Add one"}"#,
            r#"{"commandId":"Add One","title":"Add one"}"#,
            r#"{"commandId":"add","title":""}"#,
            r#"{"commandId":"add","title":"Add\none"}"#,
        ] {
            assert!(described(&with_commands(command)).is_err(), "{command}");
        }
    }

    #[test]
    fn more_commands_than_a_group_holds_are_refused() {
        let commands = |count: usize| {
            (0..count)
                .map(|number| format!(r#"{{"commandId":"c{number}","title":"Command {number}"}}"#))
                .collect::<Vec<_>>()
                .join(",")
        };

        assert!(described(&with_commands(&commands(MAXIMUM_ITEM_COUNT))).is_ok());
        assert!(described(&with_commands(&commands(MAXIMUM_ITEM_COUNT + 1))).is_err());
    }

    #[test]
    fn a_logo_from_the_catalog_reaches_the_description() {
        assert_eq!(
            described_logo(r#","logo":{"catalog":"vercel"}"#),
            Some(Logo::Catalog("vercel".to_owned()))
        );
    }

    #[test]
    fn a_logo_the_plugin_sends_reaches_the_description() {
        assert_eq!(
            described_logo(r#","logo":{"path":"M2 2h20v20H2z"}"#),
            Some(Logo::Path("M2 2h20v20H2z".to_owned()))
        );
    }

    #[test]
    fn a_plugin_without_a_logo_is_described_without_one() {
        assert_eq!(described_logo(""), None);
    }

    #[test]
    fn a_logo_the_host_cannot_use_is_dropped_and_the_plugin_stays() {
        for logo in [
            r#"{"path":"<svg onload=\"alert(1)\"/>"}"#,
            r#"{"catalog":"../vercel"}"#,
            r#"{"catalog":"vercel","path":"M2 2h20v20H2z"}"#,
            r#"{"url":"https://example.com/logo.svg"}"#,
        ] {
            assert_eq!(
                described_logo(&format!(r#","logo":{logo}"#)),
                None,
                "{logo}"
            );
        }
    }

    fn described(manifest: &str) -> Result<PluginDescription, PluginFailure> {
        read(manifest.as_bytes())
    }

    fn described_logo(logo_member: &str) -> Option<Logo> {
        let manifest = format!(r#"{{"contractVersion":1,"displayName":"Vercel"{logo_member}}}"#);
        let description = described(&manifest).unwrap();
        assert_eq!(description.display_name, "Vercel");
        description.logo
    }

    fn with_commands(commands: &str) -> String {
        format!(
            r#"{{"contractVersion":1,"displayName":"Tally","contributions":{{"commands":[{commands}]}}}}"#
        )
    }

    fn command(identifier: &str, title: &str) -> Command {
        Command {
            identifier: CommandIdentifier(identifier.to_owned()),
            title: title.to_owned(),
        }
    }
}
