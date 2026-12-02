use blossom_protocol::plugin::Refusal;
use blossom_protocol::plugin::second::Alarm;

use crate::reply::asked;

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "alarm"]
    fn alarm_function(request: u64) -> u64;
}

pub fn set(at: u64) -> Result<(), Refusal> {
    asked::<_, Alarm>(alarm_function, Alarm { at: Some(at) }).map(|_| ())
}

pub fn clear() -> Result<(), Refusal> {
    asked::<_, Alarm>(alarm_function, Alarm::default()).map(|_| ())
}
