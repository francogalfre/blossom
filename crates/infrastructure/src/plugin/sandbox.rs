use blossom_application::plugin::{PluginDescription, PluginFailure, TIME_LIMIT};
use extism::{DebugOptions, Manifest, PluginBuilder, Wasm};
use wasmtime::Config;

use super::inspection;
use super::text::{MAXIMUM_DETAIL_LENGTH, flattened};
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
    inspection::inspect(&module)?;
    let manifest = Manifest::new([Wasm::data(module)])
        .with_memory_max(MAXIMUM_MEMORY_PAGES)
        .with_timeout(TIME_LIMIT);
    let mut plugin = PluginBuilder::new(manifest)
        .with_wasmtime_config(compiling_one_function_at_a_time())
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
    translation::read(answer)
}

fn compiling_one_function_at_a_time() -> Config {
    let mut configuration = Config::new();
    configuration.parallel_compilation(false);
    configuration
}

fn failure(error: &extism::Error) -> PluginFailure {
    let cause = error.root_cause().to_string();
    if EXHAUSTION_CAUSES.contains(&cause.as_str()) {
        PluginFailure::Exhausted
    } else {
        PluginFailure::Unreadable(flattened(&format!("{error:#}"), MAXIMUM_DETAIL_LENGTH))
    }
}
