use blossom_application::plugin;

use super::button::PluginButton;
use super::row::PluginRow;

#[derive(uniffi::Enum)]
pub enum PluginBlock {
    Rows { rows: Vec<PluginRow> },
    Chips { labels: Vec<String> },
    Code { text: String },
    Buttons { buttons: Vec<PluginButton> },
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
        }
    }
}
