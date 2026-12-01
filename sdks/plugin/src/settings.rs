use std::collections::BTreeMap;

use blossom_protocol::plugin::{Refusal, SettingValues};

use crate::reply::replied;

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "settings"]
    fn settings_function() -> u64;
}

pub fn values() -> Result<BTreeMap<String, String>, Refusal> {
    replied::<SettingValues>(unsafe { settings_function() }).map(|settings| settings.values)
}
