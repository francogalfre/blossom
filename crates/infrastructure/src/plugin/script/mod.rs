mod engine;
mod exports;
mod guest;
mod interpreter;
mod source;
mod state;
mod stubs;
mod watchdog;

pub(super) use interpreter::ScriptRuntime;

#[cfg(test)]
mod tests;

pub(crate) fn is_engine_pinned() -> bool {
    engine::compiled().is_ok()
}
