use blossom_application::plugin::{PluginDescription, PluginFailure, TIME_LIMIT};
use blossom_protocol::plugin::PluginManifest;
use extism::{DebugOptions, Manifest, PluginBuilder, Wasm};

use super::translation;

const DESCRIBE_EXPORT: &str = "describe";
const MAXIMUM_MEMORY_PAGES: u32 = 256;
const MAXIMUM_ANSWER_SIZE: usize = 64 * 1024;
const FUEL_LIMIT: u64 = 2_000_000_000;
const EXHAUSTION_CAUSES: [&str; 4] = [
    "timeout",
    "oom",
    "plugin ran out of fuel",
    "wasm trap: all fuel consumed by WebAssembly",
];

pub(super) fn describe(module: Vec<u8>) -> Result<PluginDescription, PluginFailure> {
    let manifest = Manifest::new([Wasm::data(module)])
        .with_memory_max(MAXIMUM_MEMORY_PAGES)
        .with_timeout(TIME_LIMIT);
    let mut plugin = PluginBuilder::new(manifest)
        .with_cache_disabled()
        .with_fuel_limit(FUEL_LIMIT)
        .with_debug_options(DebugOptions {
            coredump: None,
            memdump: None,
            debug_info: false,
            ..DebugOptions::default()
        })
        .build()
        .map_err(|error| failure(&error))?;

    let answer = plugin
        .call::<(), &[u8]>(DESCRIBE_EXPORT, ())
        .map_err(|error| failure(&error))?;
    if answer.len() > MAXIMUM_ANSWER_SIZE {
        return Err(PluginFailure::Invalid(format!(
            "its manifest is longer than {MAXIMUM_ANSWER_SIZE} bytes"
        )));
    }
    let manifest: PluginManifest = serde_json::from_slice(answer)
        .map_err(|error| PluginFailure::Invalid(format!("its manifest cannot be read: {error}")))?;
    translation::describe(manifest)
}

fn failure(error: &extism::Error) -> PluginFailure {
    let cause = error.root_cause().to_string();
    if EXHAUSTION_CAUSES.contains(&cause.as_str()) {
        PluginFailure::Exhausted
    } else {
        PluginFailure::Unreadable(format!("{error:#}"))
    }
}
