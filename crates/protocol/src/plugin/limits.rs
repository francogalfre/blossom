pub const MAXIMUM_TEXT_LENGTH: usize = 128;
pub const MAXIMUM_INDICATOR_LENGTH: usize = 32;
pub const MAXIMUM_CODE_LENGTH: usize = 8192;
pub const MAXIMUM_ITEM_COUNT: usize = 32;
pub const MAXIMUM_SETTING_COUNT: usize = 8;
pub const MAXIMUM_SETTING_LENGTH: usize = 256;
pub(super) const COMMAND_IDENTIFIER_PATTERN: &str = "^[a-z0-9][a-z0-9._-]{0,63}$";
pub(super) const FOLDER_NAME_PATTERN: &str = "^[a-z][a-z0-9-]{0,31}$";
