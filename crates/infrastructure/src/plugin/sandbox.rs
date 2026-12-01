use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use blossom_application::plugin::{
    Access, Answer, PluginDescription, PluginFailure, Question, TIME_LIMIT,
};
use blossom_protocol::plugin::{CommandInvocation, Refusal};
use extism::{DebugOptions, Manifest, Plugin, PluginBuilder, Wasm};
use wasmtime::Config;

use super::clock::Clock;
use super::inspection;
use super::linking::{self, CallTime};
use super::surroundings::Surroundings;
use super::text::{MAXIMUM_DETAIL_LENGTH, flattened};
use super::translation;
use crate::catalog::digest;

const DESCRIBE_EXPORT: &str = "describe";
const INDICATOR_EXPORT: &str = "indicator";
const COMMAND_EXPORT: &str = "command";
const PANEL_EXPORT: &str = "panel";
const MAXIMUM_MEMORY_PAGES: u32 = 256;
const MAXIMUM_ANSWER_SIZE: usize = 64 * 1024;
const FUEL_LIMIT: u64 = 2_000_000_000;
const EXHAUSTION_CAUSES: [&str; 4] = [
    "timeout",
    "oom",
    "plugin ran out of fuel",
    "wasm trap: all fuel consumed by WebAssembly",
];

pub(super) struct Sandbox {
    plugin: Plugin,
    clock: Arc<dyn Clock>,
    call_time: CallTime,
    hosts: BTreeSet<String>,
}

impl Sandbox {
    pub(super) fn open(
        module: Vec<u8>,
        access: &Access,
        surroundings: &Surroundings,
    ) -> Result<Self, PluginFailure> {
        inspection::inspect(&module)?;
        let manifest = Manifest::new([Wasm::data(module)])
            .with_memory_max(MAXIMUM_MEMORY_PAGES)
            .with_timeout(TIME_LIMIT);
        let call_time: CallTime = Arc::new(Mutex::new(Err(Refusal::Failed)));
        PluginBuilder::new(manifest)
            .with_functions(linking::functions(access, surroundings, &call_time))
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
            .map(|plugin| Self {
                plugin,
                clock: Arc::clone(&surroundings.clock),
                call_time,
                hosts: access.hosts.clone(),
            })
            .map_err(|error| failure(&error))
    }

    pub(super) fn describe(&mut self) -> Result<PluginDescription, PluginFailure> {
        translation::read(self.call(DESCRIBE_EXPORT, &[])?)
    }

    pub(super) fn ask(&mut self, question: &Question) -> Result<Answer, PluginFailure> {
        match question {
            Question::Indicator => translation::indicator(self.call(INDICATOR_EXPORT, &[])?),
            Question::Command(command) => {
                let invocation = serde_json::to_vec(&CommandInvocation {
                    command_identifier: command.0.clone(),
                })
                .map_err(|error| PluginFailure::Unreadable(error.to_string()))?;
                let hosts = self.hosts.clone();
                translation::command(self.call(COMMAND_EXPORT, &invocation)?, &hosts)
            }
            Question::Panel => {
                let hosts = self.hosts.clone();
                translation::panel(self.call(PANEL_EXPORT, &[])?, &hosts)
            }
        }
    }

    fn call(&mut self, export: &str, input: &[u8]) -> Result<&[u8], PluginFailure> {
        *self
            .call_time
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = self.clock.now();
        let answer = self
            .plugin
            .call::<&[u8], &[u8]>(export, input)
            .map_err(|error| failure(&error))?;
        if answer.len() > MAXIMUM_ANSWER_SIZE {
            return Err(PluginFailure::Invalid(format!(
                "its answer is longer than {MAXIMUM_ANSWER_SIZE} bytes"
            )));
        }
        Ok(answer)
    }
}

pub(super) fn describe(module: Vec<u8>) -> Result<PluginDescription, PluginFailure> {
    let digest = digest(&module);
    Sandbox::open(module, &Access::default(), &Surroundings::default())?
        .describe()
        .map(|description| PluginDescription {
            digest,
            ..description
        })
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
