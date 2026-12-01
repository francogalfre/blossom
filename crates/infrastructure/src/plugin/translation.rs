use blossom_application::plugin::{
    Command, CommandIdentifier, Contributions, PluginDescription, PluginFailure,
};
use blossom_protocol::plugin::{self, CONTRACT_VERSION, MAXIMUM_ITEM_COUNT, MAXIMUM_TEXT_LENGTH};

use super::text::{flattened, is_command_identifier, is_plain_line};
use crate::logo::drawable;

const MAXIMUM_REASON_LENGTH: usize = 256;

pub(super) fn read(manifest: &[u8]) -> Result<PluginDescription, PluginFailure> {
    let unreadable = |error: serde_json::Error| {
        PluginFailure::Invalid(flattened(
            &format!("its manifest cannot be read: {error}"),
            MAXIMUM_REASON_LENGTH,
        ))
    };

    let versioned: plugin::Versioned = serde_json::from_slice(manifest).map_err(unreadable)?;
    if versioned.contract_version != CONTRACT_VERSION {
        return Err(PluginFailure::Incompatible(versioned.contract_version));
    }
    let manifest = serde_json::from_slice(manifest).map_err(unreadable)?;
    describe(manifest).map_err(PluginFailure::Invalid)
}

fn describe(manifest: plugin::PluginManifest) -> Result<PluginDescription, String> {
    Ok(PluginDescription {
        display_name: line(manifest.display_name, "name of the plugin")?,
        logo: manifest.logo.and_then(drawable),
        contributions: contributions(manifest.contributions)?,
    })
}

fn contributions(contributions: plugin::Contributions) -> Result<Contributions, String> {
    if contributions.commands.len() > MAXIMUM_ITEM_COUNT {
        return Err(format!(
            "it declares more than {MAXIMUM_ITEM_COUNT} commands"
        ));
    }
    let mut commands: Vec<Command> = Vec::new();
    for command in contributions.commands {
        if !is_command_identifier(&command.command_identifier) {
            return Err(
                "a command identifier is not lowercase letters, digits, dots, underscores and hyphens, 64 at most"
                    .to_owned(),
            );
        }
        let identifier = CommandIdentifier(command.command_identifier);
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
                contributions: Contributions {
                    has_indicator: true,
                    commands: vec![command("add", "Add one"), command("reset", "Start again")],
                    has_panel: true,
                },
            })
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
                is_plain_line(&refusal, MAXIMUM_REASON_LENGTH),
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
