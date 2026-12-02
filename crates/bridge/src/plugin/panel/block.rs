use blossom_application::plugin;

use super::button::PluginButton;
use super::link::PluginLink;
use super::meter::PluginMeter;
use super::row::PluginRow;
use super::timed::PluginTimedRow;

#[derive(uniffi::Enum)]
pub enum PluginBlock {
    Rows { rows: Vec<PluginRow> },
    Chips { labels: Vec<String> },
    Code { text: String },
    Buttons { buttons: Vec<PluginButton> },
    Meters { meters: Vec<PluginMeter> },
    Links { links: Vec<PluginLink> },
    Timers { timers: Vec<PluginTimedRow> },
}

impl From<plugin::Block> for PluginBlock {
    fn from(block: plugin::Block) -> Self {
        match block {
            plugin::Block::Rows(rows) => Self::Rows {
                rows: rows.into_iter().map(PluginRow::from).collect(),
            },
            plugin::Block::Chips(labels) => Self::Chips { labels },
            plugin::Block::Code(text) => Self::Code { text },
            plugin::Block::Buttons(buttons) => Self::Buttons {
                buttons: buttons.into_iter().map(PluginButton::from).collect(),
            },
            plugin::Block::Meters(meters) => Self::Meters {
                meters: meters.into_iter().map(PluginMeter::from).collect(),
            },
            plugin::Block::Links(links) => Self::Links {
                links: links.into_iter().map(PluginLink::from).collect(),
            },
            plugin::Block::Timers(timers) => Self::Timers {
                timers: timers.into_iter().map(PluginTimedRow::from).collect(),
            },
        }
    }
}
