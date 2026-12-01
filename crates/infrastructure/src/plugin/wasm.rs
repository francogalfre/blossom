use std::sync::Arc;

use blossom_application::plugin::{PluginFailure, TIME_LIMIT};
use extism::{DebugOptions, Manifest, Plugin, PluginBuilder, Wasm};
use wasmtime::Config;

use super::capabilities::Capabilities;
use super::inspection;
use super::linking;
use super::runtime::{Runtime, within_the_answer_size};
use super::text::{MAXIMUM_DETAIL_LENGTH, flattened};

pub(super) const MAXIMUM_MEMORY_PAGES: u32 = 256;
pub(super) const FUEL_LIMIT: u64 = 2_000_000_000;
const EXHAUSTION_CAUSES: [&str; 4] = [
    "timeout",
    "oom",
    "plugin ran out of fuel",
    "wasm trap: all fuel consumed by WebAssembly",
];

pub(super) struct WasmRuntime {
    plugin: Plugin,
}

impl WasmRuntime {
    pub(super) fn open(
        module: Vec<u8>,
        capabilities: &Arc<Capabilities>,
    ) -> Result<Self, PluginFailure> {
        inspection::inspect(&module)?;
        let manifest = Manifest::new([Wasm::data(module)])
            .with_memory_max(MAXIMUM_MEMORY_PAGES)
            .with_timeout(TIME_LIMIT);
        PluginBuilder::new(manifest)
            .with_functions(linking::functions(capabilities))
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
            .map(|plugin| Self { plugin })
            .map_err(|error| failure(&error))
    }
}

impl Runtime for WasmRuntime {
    fn call(&mut self, export: &str, input: &[u8]) -> Result<Vec<u8>, PluginFailure> {
        let answer = self
            .plugin
            .call::<&[u8], &[u8]>(export, input)
            .map_err(|error| failure(&error))?;
        within_the_answer_size(answer.len())?;
        Ok(answer.to_vec())
    }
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
