use std::sync::OnceLock;

use blossom_application::plugin::PluginFailure;
use wasmtime::{Config, Engine, InstancePre, Linker, Module};

use super::super::inspection::{self, Profile};
use super::super::text::{MAXIMUM_DETAIL_LENGTH, flattened};
use super::state::State;
use super::stubs;
use crate::catalog::digest;

pub(super) const ENGINE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/node_modules/quickjs-wasi/quickjs.wasm"
));
pub(super) const ENGINE_DIGEST: &str =
    "c0bd8f296e18cf074969f6401b9ecb72609a1323818ec2b9bf7a8f8d740d1363";
const PROFILE: Profile = Profile {
    nesting: 259,
    is_unbounded_table_allowed: true,
    initializer: Some("_initialize"),
};
const NOT_THE_ENGINE: &str = "it is not the engine of JavaScript that Blossom pins";

pub(super) struct Compiled {
    pub(super) engine: Engine,
    pub(super) instance: InstancePre<State>,
}

static COMPILED: OnceLock<Result<Compiled, PluginFailure>> = OnceLock::new();

pub(super) fn compiled() -> Result<&'static Compiled, PluginFailure> {
    COMPILED
        .get_or_init(|| compile(ENGINE))
        .as_ref()
        .map_err(Clone::clone)
}

pub(super) fn inspect(engine: &[u8]) -> Result<(), PluginFailure> {
    if digest(engine) != ENGINE_DIGEST {
        return Err(PluginFailure::Unsupported(NOT_THE_ENGINE.to_owned()));
    }
    inspection::inspect_as(engine, &PROFILE)
}

fn compile(bytes: &[u8]) -> Result<Compiled, PluginFailure> {
    inspect(bytes)?;
    let mut configuration = Config::new();
    configuration
        .consume_fuel(true)
        .epoch_interruption(true)
        .parallel_compilation(false)
        .wasm_backtrace_max_frames(None);
    let unreadable = |error: wasmtime::Error| {
        PluginFailure::Unreadable(flattened(&format!("{error:#}"), MAXIMUM_DETAIL_LENGTH))
    };
    let engine = Engine::new(&configuration).map_err(unreadable)?;
    let module = Module::new(&engine, bytes).map_err(unreadable)?;
    let mut linker = Linker::new(&engine);
    stubs::link(&mut linker).map_err(unreadable)?;
    let instance = linker.instantiate_pre(&module).map_err(unreadable)?;
    Ok(Compiled { engine, instance })
}
