use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use blossom_protocol::plugin::{CommandInvocation, CommandResult};
use extism_pdk::{Error, Json, Memory, extism};
use serde::Serialize;

use crate::Plugin;

const ANSWERED: i32 = 0;
const FAILED: i32 = 1;

pub fn describe<Described: Plugin>(plugin: &LazyLock<Mutex<Described>>) -> i32 {
    answer(Ok(lock(plugin).describe()))
}

pub fn indicator<Asked: Plugin>(plugin: &LazyLock<Mutex<Asked>>) -> i32 {
    answer(Ok(lock(plugin).indicator()))
}

pub fn command<Asked: Plugin>(plugin: &LazyLock<Mutex<Asked>>) -> i32 {
    answer(
        extism_pdk::input::<Json<CommandInvocation>>().map(|Json(invocation)| CommandResult {
            panel: lock(plugin).command(&invocation.command_identifier),
        }),
    )
}

pub fn panel<Asked: Plugin>(plugin: &LazyLock<Mutex<Asked>>) -> i32 {
    answer(
        lock(plugin)
            .panel()
            .ok_or_else(|| Error::msg("this plugin has no panel to show")),
    )
}

fn lock<Locked>(plugin: &LazyLock<Mutex<Locked>>) -> MutexGuard<'_, Locked> {
    plugin.lock().unwrap_or_else(PoisonError::into_inner)
}

fn answer<Answer: Serialize>(answer: Result<Answer, Error>) -> i32 {
    match answer.and_then(|answer| extism_pdk::output(Json(answer))) {
        Ok(()) => ANSWERED,
        Err(error) => {
            fail(&error);
            FAILED
        }
    }
}

fn fail(error: &Error) {
    if let Ok(reason) = Memory::from_bytes(error.to_string()) {
        unsafe { extism::error_set(reason.offset()) }
    }
}
