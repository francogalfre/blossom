use blossom_protocol::plugin::{Moment, Refusal};

use crate::reply::replied;

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "now"]
    fn now_function() -> u64;
}

pub fn now() -> Result<Moment, Refusal> {
    replied(unsafe { now_function() })
}
