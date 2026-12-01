use std::sync::Arc;
use std::time::Instant;

use blossom_application::plugin::{PluginFailure, TIME_LIMIT};
use wasmtime::{Error, Store, Trap, UpdateDeadline};

use super::super::capabilities::{CallTime, Capabilities};
use super::super::function::HostFunction;
use super::super::runtime::{MAXIMUM_ANSWER_SIZE, Runtime, too_long};
use super::super::text::{MAXIMUM_DETAIL_LENGTH, flattened};
use super::super::wasm::FUEL_LIMIT;
use super::engine::{self, Compiled};
use super::exports::Exports;
use super::guest::{self, Reading};
use super::source;
use super::state::State;
use super::watchdog::Watchdog;

const EVERY_INTRINSIC: u32 = u32::MAX;
const WEAK_REFERENCES: u32 = 1 << 9;
const PERFORMANCE: u32 = 1 << 10;
const INTRINSICS: u32 = EVERY_INTRINSIC & !WEAK_REFERENCES & !PERFORMANCE;
const STACK_LIMIT: i32 = 24 * 1024;
const AS_A_MODULE: i32 = 1;
const FULFILLED: i32 = 1;
const REJECTED: i32 = 2;
const SCRIPT_NAME: &[u8] = b"plugin.js";
const PRELUDE_NAME: &[u8] = b"blossom.js";
const PRELUDE: &str = include_str!("prelude.js");
const HOST_OBJECT: &[u8] = b"blossom";

type Attempt<Value> = wasmtime::Result<Result<Value, PluginFailure>>;

pub(in crate::plugin) struct ScriptRuntime {
    store: Store<State>,
    script: Option<Vec<u8>>,
    namespace: Option<i32>,
    is_broken: bool,
}

impl ScriptRuntime {
    pub(in crate::plugin) fn open(
        script: Vec<u8>,
        capabilities: Arc<Capabilities>,
        call_time: &CallTime,
    ) -> Result<Self, PluginFailure> {
        source::inspect(&script)?;
        let compiled = engine::compiled()?;
        let mut store = Store::new(&compiled.engine, State::new(capabilities, call_time));
        store.limiter(|state| state);
        store.epoch_deadline_callback(|context| {
            if Instant::now() >= context.data().deadline {
                Err(Error::from(Trap::Interrupt))
            } else {
                Ok(UpdateDeadline::Continue(1))
            }
        });
        let mut runtime = Self {
            store,
            script: Some(script),
            namespace: None,
            is_broken: false,
        };
        let watchdog = runtime.limited()?;
        let outcome = started(compiled, &mut runtime.store);
        drop(watchdog);
        runtime.settled(outcome)?;
        Ok(runtime)
    }

    fn limited(&mut self) -> Result<Watchdog, PluginFailure> {
        let deadline = Instant::now() + TIME_LIMIT;
        self.store.data_mut().deadline = deadline;
        self.store
            .set_fuel(FUEL_LIMIT)
            .map_err(|error| failure(&error, self.store.data()))?;
        self.store.set_epoch_deadline(1);
        Ok(Watchdog::start(self.store.engine().clone(), deadline))
    }

    fn settled<Value>(&mut self, attempt: Attempt<Value>) -> Result<Value, PluginFailure> {
        let settled = match attempt {
            Ok(outcome) if !self.store.data().is_out_of_memory => return outcome,
            Ok(_) => Err(PluginFailure::Exhausted),
            Err(error) => Err(failure(&error, self.store.data())),
        };
        self.is_broken = true;
        settled
    }

    fn answer(&mut self, export: &str, input: &[u8]) -> Attempt<Vec<u8>> {
        let namespace = match (self.namespace, self.script.take()) {
            (Some(namespace), _) => namespace,
            (None, Some(script)) => match evaluated(&mut self.store, &script, SCRIPT_NAME)? {
                Ok(namespace) => *self.namespace.insert(namespace),
                Err(failure) => return Ok(Err(failure)),
            },
            (None, None) => {
                return Ok(Err(PluginFailure::Unreadable(
                    "it did not run to its end".to_owned(),
                )));
            }
        };
        answered(&mut self.store, namespace, export, input)
    }
}

impl Runtime for ScriptRuntime {
    fn call(&mut self, export: &str, input: &[u8]) -> Result<Vec<u8>, PluginFailure> {
        if self.is_broken {
            return Err(PluginFailure::Unreadable(
                "an earlier call was cut off, so it has to be loaded again".to_owned(),
            ));
        }
        let watchdog = self.limited()?;
        let attempt = self.answer(export, input);
        drop(watchdog);
        self.settled(attempt)
    }
}

fn started(compiled: &Compiled, store: &mut Store<State>) -> Attempt<()> {
    let instance = compiled.instance.instantiate(&mut *store)?;
    let memory = instance
        .get_memory(&mut *store, "memory")
        .ok_or_else(|| Error::msg("the engine has no memory"))?;
    let exports = Exports::of(&instance, &mut *store)?;
    store.data_mut().found(memory, exports.clone());
    exports.initialize.call(&mut *store, ())?;
    if exports.start.call(&mut *store, INTRINSICS.cast_signed())? != 0 {
        return Ok(Err(PluginFailure::Unreadable(
            "the engine of JavaScript did not start".to_owned(),
        )));
    }
    exports.limit_stack.call(&mut *store, STACK_LIMIT)?;
    let global = exports.global.call(&mut *store, ())?;
    let host = exports.new_object.call(&mut *store, ())?;
    for function in HostFunction::ALL {
        let name = function.name().as_bytes();
        let written = guest::written(store, name)?;
        let length = i32::try_from(name.len())?;
        let callable = exports
            .new_host_function
            .call(&mut *store, (written, length, 0))?;
        let status = exports
            .set_property
            .call(&mut *store, (host, written, callable))?;
        exports.free.call(&mut *store, written)?;
        exports.free_value.call(&mut *store, callable)?;
        if status < 0 {
            return Err(Error::msg("the engine refused a function of Blossom"));
        }
    }
    let written = guest::written(store, HOST_OBJECT)?;
    let status = exports
        .set_property
        .call(&mut *store, (global, written, host))?;
    exports.free.call(&mut *store, written)?;
    exports.free_value.call(&mut *store, host)?;
    exports.free_value.call(&mut *store, global)?;
    if status < 0 {
        return Err(Error::msg("the engine refused the functions of Blossom"));
    }
    match evaluated(store, PRELUDE.as_bytes(), PRELUDE_NAME)? {
        Ok(namespace) => exports.free_value.call(&mut *store, namespace)?,
        Err(failure) => {
            return Err(Error::msg(format!(
                "the prelude of Blossom failed: {failure:?}"
            )));
        }
    }
    Ok(Ok(()))
}

fn evaluated(store: &mut Store<State>, script: &[u8], name: &[u8]) -> Attempt<i32> {
    let exports = store.data().exports()?;
    let promise = run(store, script, name)?;
    if exports.is_exception.call(&mut *store, promise)? != 0 {
        exports.free_value.call(&mut *store, promise)?;
        let thrown = thrown(store)?;
        return Ok(Err(unreadable(&format!("it does not run: {thrown}"))));
    }
    if let Err(failure) = drained(store)? {
        exports.free_value.call(&mut *store, promise)?;
        return Ok(Err(failure));
    }
    let state = exports.promise_state.call(&mut *store, promise)?;
    let outcome = match state {
        FULFILLED => Ok(exports.promise_result.call(&mut *store, promise)?),
        REJECTED => {
            let reason = exports.promise_result.call(&mut *store, promise)?;
            let described = described(store, reason)?;
            exports.free_value.call(&mut *store, reason)?;
            Err(unreadable(&format!("it threw while it ran: {described}")))
        }
        _ => Err(unreadable(
            "it waits for something when it runs, and nothing ever comes",
        )),
    };
    exports.free_value.call(&mut *store, promise)?;
    Ok(outcome)
}

fn answered(
    store: &mut Store<State>,
    namespace: i32,
    export: &str,
    input: &[u8],
) -> Attempt<Vec<u8>> {
    let exports = store.data().exports()?;
    let name = guest::written(store, export.as_bytes())?;
    let function = exports.property.call(&mut *store, (namespace, name))?;
    exports.free.call(&mut *store, name)?;
    if exports.is_function.call(&mut *store, function)? == 0 {
        exports.free_value.call(&mut *store, function)?;
        return Ok(Err(PluginFailure::Unreadable(format!(
            "it exports no function named {export}"
        ))));
    }
    let argument = guest::string(store, input)?;
    let arguments = guest::written(store, &argument.to_le_bytes())?;
    let this = exports.undefined.call(&mut *store, ())?;
    let result = exports
        .call
        .call(&mut *store, (function, this, 1, arguments))?;
    exports.free.call(&mut *store, arguments)?;
    for handle in [argument, this, function] {
        exports.free_value.call(&mut *store, handle)?;
    }
    if exports.is_exception.call(&mut *store, result)? != 0 {
        exports.free_value.call(&mut *store, result)?;
        let thrown = thrown(store)?;
        return Ok(Err(unreadable(&format!("its {export} threw {thrown}"))));
    }
    let text = guest::text(store, result, MAXIMUM_ANSWER_SIZE)?;
    exports.free_value.call(&mut *store, result)?;
    if let Err(failure) = drained(store)? {
        return Ok(Err(failure));
    }
    Ok(match text {
        Reading::Text(answer) => Ok(answer),
        Reading::TooLong => Err(too_long()),
        Reading::Other => Err(PluginFailure::Invalid(format!(
            "its {export} answered with something that is not text"
        ))),
    })
}

fn run(store: &mut Store<State>, code: &[u8], name: &[u8]) -> wasmtime::Result<i32> {
    let exports = store.data().exports()?;
    let written = guest::written(store, code)?;
    let named = guest::written(store, name)?;
    let length = i32::try_from(code.len())?;
    let result = exports
        .evaluate
        .call(&mut *store, (written, length, named, AS_A_MODULE));
    exports.free.call(&mut *store, written)?;
    exports.free.call(&mut *store, named)?;
    result
}

fn drained(store: &mut Store<State>) -> Attempt<()> {
    let exports = store.data().exports()?;
    while exports.is_job_pending.call(&mut *store, ())? != 0 {
        if exports.execute_pending_job.call(&mut *store, ())? < 0 {
            let thrown = thrown(store)?;
            return Ok(Err(unreadable(&format!("a job it left threw {thrown}"))));
        }
    }
    Ok(Ok(()))
}

fn thrown(store: &mut Store<State>) -> wasmtime::Result<String> {
    let exports = store.data().exports()?;
    let exception = exports.exception.call(&mut *store, ())?;
    let described = described(store, exception)?;
    exports.free_value.call(&mut *store, exception)?;
    Ok(described)
}

fn described(store: &mut Store<State>, value: i32) -> wasmtime::Result<String> {
    if let Reading::Text(text) = guest::text(store, value, MAXIMUM_DETAIL_LENGTH)? {
        return Ok(String::from_utf8_lossy(&text).into_owned());
    }
    let name = property(store, value, b"name")?;
    let message = property(store, value, b"message")?;
    Ok(match (name, message) {
        (Some(name), Some(message)) => format!("{name}: {message}"),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => "something that is not an error".to_owned(),
    })
}

fn property(store: &mut Store<State>, value: i32, key: &[u8]) -> wasmtime::Result<Option<String>> {
    let exports = store.data().exports()?;
    let name = guest::written(store, key)?;
    let found = exports.property.call(&mut *store, (value, name))?;
    exports.free.call(&mut *store, name)?;
    if exports.is_exception.call(&mut *store, found)? != 0 {
        exports.free_value.call(&mut *store, found)?;
        let exception = exports.exception.call(&mut *store, ())?;
        exports.free_value.call(&mut *store, exception)?;
        return Ok(None);
    }
    let text = guest::text(store, found, MAXIMUM_DETAIL_LENGTH)?;
    exports.free_value.call(&mut *store, found)?;
    Ok(match text {
        Reading::Text(text) => Some(String::from_utf8_lossy(&text).into_owned()),
        Reading::TooLong | Reading::Other => None,
    })
}

fn unreadable(detail: &str) -> PluginFailure {
    PluginFailure::Unreadable(flattened(detail, MAXIMUM_DETAIL_LENGTH))
}

fn failure(error: &Error, state: &State) -> PluginFailure {
    let is_exhausted = state.is_out_of_memory
        || matches!(
            error.downcast_ref::<Trap>(),
            Some(Trap::OutOfFuel | Trap::Interrupt)
        );
    if is_exhausted {
        PluginFailure::Exhausted
    } else {
        unreadable(&error.root_cause().to_string())
    }
}
