mod engine;
mod exports;
mod guest;
mod interpreter;
mod source;
mod state;
mod stubs;
#[cfg(test)]
mod tests;
mod watchdog;

pub(super) use interpreter::ScriptRuntime;

pub(crate) fn is_engine_pinned() -> bool {
    engine::compiled().is_ok()
}
