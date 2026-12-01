use wasmtime::{AsContext, AsContextMut, Error, Result};

use super::state::State;

const WORD: usize = 4;

pub(super) enum Reading {
    Text(Vec<u8>),
    TooLong,
    Other,
}

pub(super) fn written(context: &mut impl AsContextMut<Data = State>, text: &[u8]) -> Result<i32> {
    let exports = context.as_context().data().exports()?;
    let length = i32::try_from(text.len()).map_err(|_| out_of_memory(context))?;
    let pointer = exports
        .allocate
        .call(context.as_context_mut(), length.saturating_add(1))?;
    if pointer == 0 {
        return Err(out_of_memory(context));
    }
    let memory = context.as_context().data().memory()?;
    let start = address(pointer);
    let destination = memory
        .data_mut(context.as_context_mut())
        .get_mut(start..start.saturating_add(text.len()).saturating_add(1))
        .ok_or_else(outside)?;
    destination[..text.len()].copy_from_slice(text);
    destination[text.len()] = 0;
    Ok(pointer)
}

pub(super) fn string(context: &mut impl AsContextMut<Data = State>, text: &[u8]) -> Result<i32> {
    let exports = context.as_context().data().exports()?;
    let pointer = written(context, text)?;
    let length = i32::try_from(text.len()).map_err(|_| out_of_memory(context))?;
    let handle = exports
        .new_string
        .call(context.as_context_mut(), (pointer, length));
    exports.free.call(context.as_context_mut(), pointer)?;
    handle
}

pub(super) fn text(
    context: &mut impl AsContextMut<Data = State>,
    handle: i32,
    limit: usize,
) -> Result<Reading> {
    let exports = context.as_context().data().exports()?;
    if exports.is_string.call(context.as_context_mut(), handle)? == 0 {
        return Ok(Reading::Other);
    }
    let length_pointer = exports.allocate.call(context.as_context_mut(), 4)?;
    if length_pointer == 0 {
        return Err(out_of_memory(context));
    }
    let pointer = exports
        .string
        .call(context.as_context_mut(), (handle, length_pointer))?;
    let length = word(context, length_pointer)? as usize;
    exports
        .free
        .call(context.as_context_mut(), length_pointer)?;
    if pointer == 0 {
        return Err(out_of_memory(context));
    }
    let text = if length > limit {
        Reading::TooLong
    } else {
        Reading::Text(bytes(context, pointer, length)?)
    };
    exports
        .free_string
        .call(context.as_context_mut(), pointer)?;
    Ok(text)
}

pub(super) fn bytes(
    context: &impl AsContext<Data = State>,
    pointer: i32,
    length: usize,
) -> Result<Vec<u8>> {
    let memory = context.as_context().data().memory()?;
    let start = address(pointer);
    memory
        .data(context)
        .get(start..start.saturating_add(length))
        .map(<[u8]>::to_vec)
        .ok_or_else(outside)
}

pub(super) fn word(context: &impl AsContext<Data = State>, pointer: i32) -> Result<u32> {
    let read = bytes(context, pointer, WORD)?;
    let mut word = [0; WORD];
    word.copy_from_slice(&read);
    Ok(u32::from_le_bytes(word))
}

pub(super) fn write(
    context: &mut impl AsContextMut<Data = State>,
    pointer: i32,
    written: &[u8],
) -> Result<()> {
    let memory = context.as_context().data().memory()?;
    let start = address(pointer);
    memory
        .data_mut(context.as_context_mut())
        .get_mut(start..start.saturating_add(written.len()))
        .ok_or_else(outside)?
        .copy_from_slice(written);
    Ok(())
}

pub(super) fn zeroed(
    context: &mut impl AsContextMut<Data = State>,
    pointer: i32,
    length: usize,
) -> Result<()> {
    let memory = context.as_context().data().memory()?;
    let start = address(pointer);
    memory
        .data_mut(context.as_context_mut())
        .get_mut(start..start.saturating_add(length))
        .ok_or_else(outside)?
        .fill(0);
    Ok(())
}

pub(super) fn address(pointer: i32) -> usize {
    pointer.cast_unsigned() as usize
}

fn out_of_memory(context: &mut impl AsContextMut<Data = State>) -> Error {
    context.as_context_mut().data_mut().is_out_of_memory = true;
    Error::msg("the engine ran out of memory")
}

fn outside() -> Error {
    Error::msg("the engine named memory it does not have")
}
