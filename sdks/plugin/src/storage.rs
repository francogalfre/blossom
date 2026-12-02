use blossom_protocol::plugin::Refusal;
use blossom_protocol::plugin::second::KeptText;

use crate::reply::{asked, replied};

#[link(wasm_import_module = "extism:host/user")]
unsafe extern "C" {
    #[link_name = "recall"]
    fn recall_function() -> u64;
    #[link_name = "remember"]
    fn remember_function(request: u64) -> u64;
}

pub fn recall() -> Result<String, Refusal> {
    replied::<KeptText>(unsafe { recall_function() }).map(|kept| kept.text)
}

pub fn remember(text: &str) -> Result<(), Refusal> {
    asked::<_, KeptText>(
        remember_function,
        KeptText {
            text: text.to_owned(),
        },
    )
    .map(|_| ())
}
