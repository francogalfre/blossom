mod key;
mod refused;
mod value;

pub use key::SettingKey;
pub use refused::RefusedSetting;
pub use value::{MAXIMUM_SETTING_LENGTH, is_setting_value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub key: SettingKey,
    pub title: String,
    pub help: Option<String>,
    pub default: String,
}
