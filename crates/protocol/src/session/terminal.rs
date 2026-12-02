use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionTerminal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processes: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_identifier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iterm_session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tmux_socket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tmux_pane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wezterm_socket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wezterm_pane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kitty_socket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kitty_window: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zellij_session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zellij_pane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmux_surface: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub zed: bool,
}

pub(super) fn readable_terminal<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<Option<Box<SessionTerminal>>, Source::Error> {
    Ok(serde_json::from_value(Value::deserialize(deserializer)?).ok())
}
