use std::collections::{BTreeMap, BTreeSet};

use blossom_application::plugin::{
    Access, Alert, Answer, Block, Button, Command, CommandIdentifier, Contributions, Credential,
    CredentialKind, Folder, FolderName, Indicator, Link, MAXIMUM_SETTING_LENGTH, Meter, Panel,
    PluginDescription, PluginFailure, Row, Setting, SettingKey, TimedRow, Timer, is_setting_value,
};
use blossom_contract::{self as second, LATEST_MOMENT};
use blossom_domain::address::WebAddress;
use blossom_domain::session::Progress;
use blossom_protocol::plugin::{
    self, CONTRACT_VERSION, MAXIMUM_CODE_LENGTH, MAXIMUM_INDICATOR_LENGTH, MAXIMUM_ITEM_COUNT,
    MAXIMUM_LINK_LENGTH, MAXIMUM_SETTING_COUNT, MAXIMUM_TEXT_LENGTH,
};
use serde::de::DeserializeOwned;

use super::files::is_under_home;
use super::network::LOCAL_HOSTS;
use super::text::{
    MAXIMUM_DETAIL_LENGTH, flattened, is_command_identifier, is_folder_name, is_host_name,
    is_plain_line, is_plain_text,
};
use crate::logo::drawable;

const SECURE_SCHEME: &str = "https://";

pub(super) fn read(manifest: &[u8]) -> Result<PluginDescription, PluginFailure> {
    let unreadable = |error: serde_json::Error| {
        PluginFailure::Invalid(flattened(
            &format!("its manifest cannot be read: {error}"),
            MAXIMUM_DETAIL_LENGTH,
        ))
    };

    let versioned: plugin::Versioned = serde_json::from_slice(manifest).map_err(unreadable)?;
    let version = versioned.contract_version;
    if !(CONTRACT_VERSION..=second::CONTRACT_VERSION).contains(&version) {
        return Err(PluginFailure::Incompatible(version));
    }
    let manifest = serde_json::from_slice(manifest).map_err(unreadable)?;
    describe(manifest).map_err(PluginFailure::Invalid)
}

pub(super) fn indicator(answer: &[u8], version: u32) -> Result<Answer, PluginFailure> {
    let indicator: Option<second::Indicator> = parsed(answer)?;
    let Some(indicator) = indicator else {
        return Ok(Answer::Indicator(None));
    };
    let checked = Indicator {
        label: short_line(indicator.label, "label of the indicator")
            .map_err(PluginFailure::Invalid)?,
        value: short_line(indicator.value, "value of the indicator")
            .map_err(PluginFailure::Invalid)?,
    };
    match indicator
        .timer
        .filter(|_| version >= second::CONTRACT_VERSION)
    {
        Some(timer) => Ok(Answer::TimedIndicator {
            indicator: checked,
            timer: self::timer(timer).map_err(PluginFailure::Invalid)?,
        }),
        None => Ok(Answer::Indicator(Some(checked))),
    }
}

pub(super) fn command(
    answer: &[u8],
    hosts: &BTreeSet<String>,
    version: u32,
) -> Result<Answer, PluginFailure> {
    let result: second::CommandResult = parsed(answer)?;
    result
        .panel
        .map(|panel| described_panel(panel, hosts, version))
        .transpose()
        .map(Answer::Command)
        .map_err(PluginFailure::Invalid)
}

pub(super) fn panel(
    answer: &[u8],
    hosts: &BTreeSet<String>,
    version: u32,
) -> Result<Answer, PluginFailure> {
    described_panel(parsed(answer)?, hosts, version)
        .map(Answer::Panel)
        .map_err(PluginFailure::Invalid)
}

pub(super) fn wake(answer: &[u8]) -> Result<Answer, PluginFailure> {
    let awakening: second::Awakening = parsed(answer)?;
    awakening
        .alert
        .map(|alert| {
            Ok(Alert {
                title: line(alert.title, "title of the alert")?,
                detail: alert
                    .detail
                    .map(|detail| line(detail, "detail of the alert"))
                    .transpose()?,
            })
        })
        .transpose()
        .map(Answer::Wake)
        .map_err(PluginFailure::Invalid)
}

fn timer(timer: second::Timer) -> Result<Timer, String> {
    let (timer, moment) = match timer {
        second::Timer::Until(moment) => (Timer::Until(moment), moment),
        second::Timer::Since(moment) => (Timer::Since(moment), moment),
    };
    if moment <= LATEST_MOMENT {
        Ok(timer)
    } else {
        Err(format!(
            "a timer names the moment {moment}, past {LATEST_MOMENT}, the last second of the year 9999"
        ))
    }
}

fn parsed<Shape: DeserializeOwned>(answer: &[u8]) -> Result<Shape, PluginFailure> {
    serde_json::from_slice(answer).map_err(|error| {
        PluginFailure::Invalid(flattened(
            &format!("its answer cannot be read: {error}"),
            MAXIMUM_DETAIL_LENGTH,
        ))
    })
}

fn described_panel(
    panel: second::Panel,
    hosts: &BTreeSet<String>,
    version: u32,
) -> Result<Panel, String> {
    Ok(Panel {
        title: line(panel.title, "title of the panel")?,
        subtitle: panel
            .subtitle
            .map(|subtitle| line(subtitle, "subtitle of the panel"))
            .transpose()?,
        blocks: counted(panel.blocks, "blocks", 0)?
            .into_iter()
            .map(|block| self::block(block, hosts, version))
            .collect::<Result<_, _>>()?,
    })
}

fn block(block: second::Block, hosts: &BTreeSet<String>, version: u32) -> Result<Block, String> {
    Ok(match block {
        second::Block::Rows { rows } => Block::Rows(
            counted(rows, "rows", 1)?
                .into_iter()
                .map(row)
                .collect::<Result<_, _>>()?,
        ),
        second::Block::Chips { chips } => Block::Chips(
            counted(chips, "chips", 1)?
                .into_iter()
                .map(|chip| line(chip.label, "label of a chip"))
                .collect::<Result<_, _>>()?,
        ),
        second::Block::Code { text } => {
            if !is_plain_text(&text, MAXIMUM_CODE_LENGTH) {
                return Err(format!(
                    "a code block is not plain text of {MAXIMUM_CODE_LENGTH} characters at most"
                ));
            }
            Block::Code(text)
        }
        second::Block::Buttons { buttons } => Block::Buttons(
            counted(buttons, "buttons", 1)?
                .into_iter()
                .map(button)
                .collect::<Result<_, _>>()?,
        ),
        second::Block::Meters { meters } => Block::Meters(
            counted(meters, "meters", 1)?
                .into_iter()
                .map(meter)
                .collect::<Result<_, _>>()?,
        ),
        second::Block::Links { links } => Block::Links(
            counted(links, "links", 1)?
                .into_iter()
                .map(|link| self::link(link, hosts))
                .collect::<Result<_, _>>()?,
        ),
        second::Block::Timers { timers } => {
            if version < second::CONTRACT_VERSION {
                return Err(format!(
                    "a block of timers needs version {} of the contract",
                    second::CONTRACT_VERSION
                ));
            }
            Block::Timers(
                counted(timers, "timers", 1)?
                    .into_iter()
                    .map(timed_row)
                    .collect::<Result<_, _>>()?,
            )
        }
    })
}

fn timed_row(row: second::TimedRow) -> Result<TimedRow, String> {
    Ok(TimedRow {
        title: line(row.title, "title of a timer")?,
        subtitle: row
            .subtitle
            .map(|subtitle| line(subtitle, "subtitle of a timer"))
            .transpose()?,
        timer: timer(row.timer)?,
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
        status: row.status.map(crate::stage::status),
    })
}

fn meter(meter: plugin::Meter) -> Result<Meter, String> {
    Ok(Meter {
        label: line(meter.label, "label of a meter")?,
        value: meter
            .value
            .map(|value| line(value, "value of a meter"))
            .transpose()?,
        progress: meter.progress.map(progress).transpose()?,
    })
}

fn progress(progress: plugin::Progress) -> Result<Progress, String> {
    Progress::new(progress.completed, progress.total).ok_or_else(|| {
        format!(
            "a meter has {} done out of {}, where the total is above zero and nothing passes it",
            progress.completed, progress.total
        )
    })
}

fn link(link: plugin::Link, hosts: &BTreeSet<String>) -> Result<Link, String> {
    let label = line(link.label, "label of a link")?;
    let (host, address) = linked_host(&link.url)
        .zip(WebAddress::parse(&link.url))
        .ok_or_else(|| {
            format!(
                "a link is not an address of `https` with a plain host and no user or port, in {MAXIMUM_LINK_LENGTH} printable ASCII characters at most"
            )
        })?;
    if is_the_machine_or_a_number(host) || !hosts.contains(host) {
        return Err(format!(
            "a link opens `{host}`, which is not a host of the network it was granted"
        ));
    }
    Ok(Link { label, address })
}

fn is_the_machine_or_a_number(host: &str) -> bool {
    let last = host.rsplit('.').next().unwrap_or(host);
    let is_a_number = last.bytes().all(|byte| byte.is_ascii_digit()) || last.starts_with("0x");
    LOCAL_HOSTS.contains(&host) || host.ends_with(".localhost") || is_a_number
}

fn linked_host(url: &str) -> Option<&str> {
    let is_plain =
        url.len() <= MAXIMUM_LINK_LENGTH && url.bytes().all(|byte| byte.is_ascii_graphic());
    let rest = url.strip_prefix(SECURE_SCHEME).filter(|_| is_plain)?;
    let host = rest.split(['/', '?', '#']).next()?;
    is_host_name(host).then_some(host)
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

fn describe(manifest: second::PluginManifest) -> Result<PluginDescription, String> {
    let is_second = manifest.contract_version >= second::CONTRACT_VERSION;
    let asks_for_alerts = manifest.permissions.alerts && is_second;
    let links = match is_second {
        true => links(manifest.permissions.links.clone())?,
        false => BTreeSet::new(),
    };
    Ok(PluginDescription {
        contract_version: manifest.contract_version,
        asks_for_alerts,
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
        links,
    })
}

fn links(hosts: Vec<String>) -> Result<BTreeSet<String>, String> {
    if let Some(host) = hosts
        .iter()
        .find(|host| !is_host_name(host) || is_the_machine_or_a_number(host))
    {
        return Err(format!(
            "it links to `{}`, which is not the plain name of a host outside the machine",
            flattened(host, MAXIMUM_TEXT_LENGTH)
        ));
    }
    scope(hosts, "hosts it links to")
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

fn asks(permissions: second::Permissions) -> Result<Access, String> {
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
    use blossom_domain::session::StageStatus;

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
                contract_version: 1,
                asks_for_alerts: false,
                links: Default::default(),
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
        for version in [0, 3] {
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

    #[test]
    fn a_panel_carries_the_state_of_a_row_its_meters_and_its_links() {
        let answer = shown(
            r#"[
                {"block":"rows","rows":[
                    {"title":"Build","value":"42s","status":"completed"},
                    {"title":"Test","status":"in_progress"},
                    {"title":"Deploy","status":"pending"},
                    {"title":"Lint","status":"failed"},
                    {"title":"Docs","status":"skipped"},
                    {"title":"Notes"}
                ]},
                {"block":"meters","meters":[
                    {"label":"Requests","value":"4200 of 5000","progress":{"completed":4200,"total":5000}},
                    {"label":"Copying"},
                    {"label":"Empty","progress":{"completed":0,"total":1}},
                    {"label":"Full","progress":{"completed":18446744073709551615,"total":18446744073709551615}}
                ]},
                {"block":"links","links":[{"label":"Open the run","url":"https://api.example.com/runs/1?tab=jobs#build"}]}
            ]"#,
        )
        .unwrap();

        let Answer::Panel(panel) = answer else {
            panic!("{answer:?} is not a panel");
        };
        let Block::Rows(rows) = &panel.blocks[0] else {
            panic!("{:?} are not rows", panel.blocks[0]);
        };
        assert_eq!(
            rows.iter().map(|row| row.status).collect::<Vec<_>>(),
            [
                Some(StageStatus::Completed),
                Some(StageStatus::Working),
                Some(StageStatus::Pending),
                Some(StageStatus::Failed),
                Some(StageStatus::Skipped),
                None
            ]
        );
        assert_eq!(
            panel.blocks[1],
            Block::Meters(vec![
                Meter {
                    label: "Requests".to_owned(),
                    value: Some("4200 of 5000".to_owned()),
                    progress: Progress::new(4200, 5000),
                },
                Meter {
                    label: "Copying".to_owned(),
                    value: None,
                    progress: None,
                },
                Meter {
                    label: "Empty".to_owned(),
                    value: None,
                    progress: Progress::new(0, 1),
                },
                Meter {
                    label: "Full".to_owned(),
                    value: None,
                    progress: Progress::new(u64::MAX, u64::MAX),
                },
            ])
        );
        assert_eq!(
            panel.blocks[2],
            Block::Links(vec![Link {
                label: "Open the run".to_owned(),
                address: WebAddress::parse("https://api.example.com/runs/1?tab=jobs#build")
                    .unwrap(),
            }])
        );
    }

    #[test]
    fn a_meter_past_its_bounds_or_with_numbers_that_are_not_whole_is_refused() {
        for progress in [
            r#"{"completed":2,"total":1}"#,
            r#"{"completed":0,"total":0}"#,
            r#"{"completed":-1,"total":1}"#,
            r#"{"completed":1,"total":-1}"#,
            r#"{"completed":0.5,"total":1}"#,
            r#"{"completed":1,"total":1e309}"#,
            r#"{"completed":18446744073709551616,"total":18446744073709551616}"#,
            r#"{"completed":"NaN","total":1}"#,
            r#"{"completed":1}"#,
            r#""half""#,
        ] {
            let meters = format!(
                r#"[{{"block":"meters","meters":[{{"label":"Used","progress":{progress}}}]}}]"#
            );

            assert!(
                matches!(shown(&meters), Err(PluginFailure::Invalid(_))),
                "{progress}"
            );
        }
        for meter in [
            r#"{"label":""}"#,
            r#"{"label":"Used","value":""}"#,
            r#"{"label":"Us\u202eed"}"#,
            r#"{"label":"Used","value":"two\nlines"}"#,
            &format!(r#"{{"label":"{}"}}"#, "a".repeat(MAXIMUM_TEXT_LENGTH + 1)),
        ] {
            let meters = format!(r#"[{{"block":"meters","meters":[{meter}]}}]"#);

            assert!(
                matches!(shown(&meters), Err(PluginFailure::Invalid(_))),
                "{meter}"
            );
        }
    }

    #[test]
    fn a_link_that_is_not_a_plain_secure_address_is_refused() {
        let longest = format!(
            "https://api.example.com/{}",
            "a".repeat(MAXIMUM_LINK_LENGTH - 24)
        );
        assert_eq!(longest.len(), MAXIMUM_LINK_LENGTH);
        assert!(shown(&links(&longest)).is_ok());

        for url in [
            format!("{longest}a"),
            "http://api.example.com/".to_owned(),
            "HTTPS://api.example.com/".to_owned(),
            "https://".to_owned(),
            "https:///etc/passwd".to_owned(),
            "https://user@api.example.com/".to_owned(),
            "https://user:secret@api.example.com/".to_owned(),
            "https://api.example.com:8443/".to_owned(),
            "https://API.example.com/".to_owned(),
            "https://api.example.com./".to_owned(),
            "https://[::1]/".to_owned(),
            "https://api.example.com/a b".to_owned(),
            "https://api.example.com/\\u202emoc".to_owned(),
            "https://api.ex\\u0430mple.com/".to_owned(),
            "https://api.example.com/\\n".to_owned(),
            "javascript:alert(1)".to_owned(),
            "file:///Applications/Calculator.app".to_owned(),
            "vscode://open".to_owned(),
            " https://api.example.com/".to_owned(),
            String::new(),
        ] {
            assert!(
                matches!(shown(&links(&url)), Err(PluginFailure::Invalid(_))),
                "{url}"
            );
        }
    }

    #[test]
    fn a_link_opens_only_a_host_the_plugin_was_granted_and_never_the_machine() {
        let granted = BTreeSet::from(["api.example.com".to_owned(), "localhost".to_owned()]);
        let opening = |url: &str| panel(panel_answer(&links(url)).as_bytes(), &granted, 1);

        assert!(opening("https://api.example.com").is_ok());
        assert!(opening("https://api.example.com?x").is_ok());
        assert!(opening("https://api.example.com#").is_ok());
        for host in [
            "localhost",
            "127.0.0.1",
            "127.1",
            "2130706433",
            "0x7f.1",
            "0",
            "app.localhost",
            "203.0.113.9",
        ] {
            let granted = BTreeSet::from([host.to_owned()]);
            let url = format!("https://{host}/");
            assert!(
                matches!(
                    panel(panel_answer(&links(&url)).as_bytes(), &granted, 1),
                    Err(PluginFailure::Invalid(_))
                ),
                "{host}"
            );
        }
        for url in [
            "https://api.example.com\\\\@evil.example/",
            "https://api.example.com%2F@evil.example/",
            "https://api%2Eexample.com/",
            "https://api.example.com;@evil.example/",
            "https://example.com/",
            "https://other.example.com/",
            "https://api.example.com.evil.example/",
            "https://localhost/",
            "https://127.0.0.1/",
        ] {
            assert!(
                matches!(opening(url), Err(PluginFailure::Invalid(_))),
                "{url}"
            );
        }
        assert!(matches!(
            panel(
                panel_answer(&links("https://api.example.com/")).as_bytes(),
                &BTreeSet::new(),
                1
            ),
            Err(PluginFailure::Invalid(_))
        ));
        assert!(matches!(
            super::command(
                format!(
                    r#"{{"panel":{}}}"#,
                    panel_answer(&links("https://other.example.com/"))
                )
                .as_bytes(),
                &granted,
                1
            ),
            Err(PluginFailure::Invalid(_))
        ));
    }

    #[test]
    fn a_block_of_new_kinds_holds_one_item_at_least_and_no_more_than_a_list() {
        let many = |count: usize, item: &str| vec![item; count].join(",");
        let link = r#"{"label":"Open","url":"https://api.example.com/"}"#;
        let meter = r#"{"label":"Used"}"#;

        for (block, item) in [("meters", meter), ("links", link)] {
            let with = |count: usize| {
                shown(&format!(
                    r#"[{{"block":"{block}","{block}":[{}]}}]"#,
                    many(count, item)
                ))
            };

            assert!(with(1).is_ok(), "{block}");
            assert!(with(MAXIMUM_ITEM_COUNT).is_ok(), "{block}");
            assert!(with(0).is_err(), "{block}");
            assert!(with(MAXIMUM_ITEM_COUNT + 1).is_err(), "{block}");
        }
    }

    fn shown(blocks: &str) -> Result<Answer, PluginFailure> {
        panel(
            panel_answer(blocks).as_bytes(),
            &BTreeSet::from(["api.example.com".to_owned()]),
            1,
        )
    }

    fn panel_answer(blocks: &str) -> String {
        format!(r#"{{"title":"Runs","blocks":{blocks}}}"#)
    }

    fn links(url: &str) -> String {
        format!(r#"[{{"block":"links","links":[{{"label":"Open","url":"{url}"}}]}}]"#)
    }

    #[test]
    fn only_a_manifest_of_the_second_version_asks_for_alerts() {
        let asking = |version: u32| {
            described(&format!(
                r#"{{"contractVersion":{version},"displayName":"Focus","permissions":{{"alerts":true}}}}"#
            ))
            .map(|description| (description.contract_version, description.asks_for_alerts))
        };

        assert_eq!(asking(1), Ok((1, false)));
        assert_eq!(asking(2), Ok((2, true)));
    }

    #[test]
    fn a_manifest_of_the_second_version_names_hosts_it_links_to_and_never_the_machine() {
        let linking = |version: u32, hosts: &str| {
            described(&format!(
                r#"{{"contractVersion":{version},"displayName":"Reviews","permissions":{{"network":{{"hosts":["api.example.com"],"credentials":[{{"host":"api.example.com","kind":"bearer"}}]}},"links":[{hosts}]}}}}"#
            ))
            .map(|description| (description.links, description.credentials.len()))
        };

        assert_eq!(
            linking(2, r#""example.com""#),
            Ok((BTreeSet::from(["example.com".to_owned()]), 1))
        );
        assert_eq!(linking(1, r#""example.com""#), Ok((BTreeSet::new(), 1)));
        for host in [
            r#""localhost""#,
            r#""app.localhost""#,
            r#""127.0.0.1""#,
            r#""0x7f.1""#,
            r#""https://example.com""#,
            r#""*.example.com""#,
            r#""Example.com""#,
            &[r#""example.com""#; 33].join(","),
        ] {
            assert!(
                matches!(linking(2, host), Err(PluginFailure::Invalid(_))),
                "{host}"
            );
        }
    }

    #[test]
    fn a_link_opens_a_host_it_links_to_as_one_it_reaches() {
        let opened = BTreeSet::from(["api.example.com".to_owned(), "example.com".to_owned()]);
        let opening = |url: &str| panel(panel_answer(&links(url)).as_bytes(), &opened, 2);

        assert!(opening("https://example.com/pulls/1").is_ok());
        assert!(opening("http://example.com/pulls/1").is_err());
        assert!(opening("https://other.example.com/").is_err());
    }

    #[test]
    fn a_timer_is_read_only_from_a_plugin_of_the_second_version_and_up_to_the_year_9999() {
        let timed = br#"{"label":"Focus","value":"Over","timer":{"until":1764583200}}"#;
        let late = br#"{"label":"Focus","value":"Over","timer":{"since":253402300800}}"#;
        let indicator = Indicator {
            label: "Focus".to_owned(),
            value: "Over".to_owned(),
        };

        assert_eq!(
            super::indicator(timed, 1),
            Ok(Answer::Indicator(Some(indicator.clone())))
        );
        assert_eq!(
            super::indicator(timed, 2),
            Ok(Answer::TimedIndicator {
                indicator,
                timer: Timer::Until(1_764_583_200),
            })
        );
        assert!(matches!(
            super::indicator(late, 2),
            Err(PluginFailure::Invalid(_))
        ));
        let timers = r#"[{"block":"timers","timers":[{"title":"Focus","timer":{"until":1}}]}]"#;
        let granted = BTreeSet::new();
        assert!(matches!(
            panel(panel_answer(timers).as_bytes(), &granted, 1),
            Err(PluginFailure::Invalid(_))
        ));
        assert!(panel(panel_answer(timers).as_bytes(), &granted, 2).is_ok());
    }

    #[test]
    fn a_wake_answers_with_nothing_or_with_an_alert_of_plain_lines() {
        assert_eq!(wake(b"{}"), Ok(Answer::Wake(None)));
        assert_eq!(
            wake(br#"{"alert":{"title":"Focus is over","detail":"Take 5 minutes."}}"#),
            Ok(Answer::Wake(Some(Alert {
                title: "Focus is over".to_owned(),
                detail: Some("Take 5 minutes.".to_owned()),
            })))
        );
        for alert in [
            r#"{"alert":{"title":""}}"#,
            r#"{"alert":{"title":"Claude\nneeds you"}}"#,
            "{\"alert\":{\"title\":\"Focus\",\"detail\":\"\u{202e}over\"}}",
        ] {
            assert!(
                matches!(wake(alert.as_bytes()), Err(PluginFailure::Invalid(_))),
                "{alert}"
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
