use std::time::Instant;

use wasmtime::{AsContextMut, Caller, Error, Linker, Result};

use super::super::function::HostFunction;
use super::guest::{self, Reading};
use super::state::State;

const SYSTEM: &str = "wasi_snapshot_preview1";
const EMBEDDER: &str = "env";

const SUCCESS: i32 = 0;
const BAD_DESCRIPTOR: i32 = 8;
const INVALID: i32 = 28;
const NANOSECONDS: u64 = 1_000_000_000;
const SLICE: usize = 8;
const MAXIMUM_SLICES: i32 = 1_024;
const NOTHING: i32 = 0;

pub(super) fn link(linker: &mut Linker<State>) -> Result<()> {
    linker.func_wrap(
        EMBEDDER,
        "host_get_timezone_offset",
        |caller: Caller<'_, State>, _high: i32, _low: i32| {
            caller
                .data()
                .moment()
                .map_or(0, |moment| moment.offset_seconds)
        },
    )?;
    linker.func_wrap(EMBEDDER, "host_interrupt", || NOTHING)?;
    linker.func_wrap(
        EMBEDDER,
        "host_promise_rejection",
        |mut caller: Caller<'_, State>, promise: i32, reason: i32, _is_handled: i32| {
            let exports = caller.data().exports()?;
            exports.free_value.call(&mut caller, promise)?;
            exports.free_value.call(&mut caller, reason)
        },
    )?;
    linker.func_wrap(
        EMBEDDER,
        "host_module_normalize",
        |_base: i32, _name: i32| NOTHING,
    )?;
    linker.func_wrap(EMBEDDER, "host_module_load", |_name: i32, _length: i32| {
        NOTHING
    })?;
    linker.func_wrap(EMBEDDER, "host_call", called)?;
    linker.func_wrap(
        SYSTEM,
        "clock_time_get",
        |mut caller: Caller<'_, State>, _clock: i32, _precision: i64, result: i32| {
            let nanoseconds = caller
                .data()
                .moment()
                .map_or(0, |moment| moment.seconds.saturating_mul(NANOSECONDS));
            guest::write(&mut caller, result, &nanoseconds.to_le_bytes())?;
            Ok(SUCCESS)
        },
    )?;
    linker.func_wrap(SYSTEM, "fd_close", |_descriptor: i32| BAD_DESCRIPTOR)?;
    linker.func_wrap(SYSTEM, "fd_fdstat_get", |_descriptor: i32, _stat: i32| {
        BAD_DESCRIPTOR
    })?;
    linker.func_wrap(
        SYSTEM,
        "fd_seek",
        |_descriptor: i32, _offset: i64, _whence: i32, _result: i32| BAD_DESCRIPTOR,
    )?;
    linker.func_wrap(SYSTEM, "fd_write", discarded)?;
    linker.func_wrap(
        SYSTEM,
        "random_get",
        |mut caller: Caller<'_, State>, pointer: i32, length: i32| {
            let length = usize::try_from(length).map_err(|_| Error::msg("a negative length"))?;
            guest::zeroed(&mut caller, pointer, length)?;
            Ok(SUCCESS)
        },
    )?;
    Ok(())
}

fn discarded(
    mut caller: Caller<'_, State>,
    _descriptor: i32,
    slices: i32,
    count: i32,
    written: i32,
) -> Result<i32> {
    if !(0..=MAXIMUM_SLICES).contains(&count) {
        return Ok(INVALID);
    }
    let mut total: u32 = 0;
    for index in 0..count.cast_unsigned() as usize {
        let length_at = guest::address(slices) + index * SLICE + SLICE / 2;
        let pointer = i32::try_from(length_at).map_err(|_| Error::msg("a slice out of reach"))?;
        total = total.saturating_add(guest::word(&caller, pointer)?);
    }
    guest::write(&mut caller, written, &total.to_le_bytes())?;
    Ok(SUCCESS)
}

fn called(
    mut caller: Caller<'_, State>,
    name: i32,
    name_length: i32,
    _this: i32,
    count: i32,
    arguments: i32,
) -> Result<i32> {
    let name_length =
        usize::try_from(name_length).map_err(|_| Error::msg("a name of negative length"))?;
    let name = guest::bytes(&caller, name, name_length)?;
    let function = HostFunction::named(&name)
        .ok_or_else(|| Error::msg("the plugin called a function Blossom does not have"))?;
    let request = if function.takes_a_request() {
        if count != 1 {
            return Err(refused(function, "one text"));
        }
        let handle = guest::word(&caller, arguments)?.cast_signed();
        match guest::text(&mut caller, handle, usize::MAX)? {
            Reading::Text(request) => request,
            Reading::TooLong | Reading::Other => return Err(refused(function, "text")),
        }
    } else {
        Vec::new()
    };
    let state = caller.data();
    let time_left = state.deadline.saturating_duration_since(Instant::now());
    let reply = state
        .capabilities
        .answer(function, &request, Some(time_left))
        .map_err(Error::msg)?;
    guest::string(&mut caller.as_context_mut(), &reply)
}

fn refused(function: HostFunction, wanted: &str) -> Error {
    Error::msg(format!(
        "the plugin called {} with something other than {wanted}",
        function.name()
    ))
}
