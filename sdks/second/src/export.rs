use std::sync::{LazyLock, Mutex, MutexGuard};

use blossom_contract::{Awakening, CommandResult};
use blossom_protocol::plugin::CommandInvocation;
use extism_pdk::{Error, Json, Memory, extism};
use serde::Serialize;

use crate::Plugin;

const ANSWERED: i32 = 0;
const FAILED: i32 = 1;
const UNFINISHED_CALL: &str =
    "an earlier call to this plugin did not finish, so it has to be loaded again";

pub fn describe<Described: Plugin>(plugin: &LazyLock<Mutex<Described>>) -> i32 {
    answer(lock(plugin).map(|plugin| plugin.describe()))
}

pub fn indicator<Asked: Plugin>(plugin: &LazyLock<Mutex<Asked>>) -> i32 {
    answer(lock(plugin).map(|mut plugin| plugin.indicator()))
}

pub fn command<Asked: Plugin>(plugin: &LazyLock<Mutex<Asked>>) -> i32 {
    answer(lock(plugin).and_then(|mut plugin| {
        let Json(invocation) = extism_pdk::input::<Json<CommandInvocation>>()?;
        Ok(CommandResult {
            panel: plugin.command(&invocation.command_identifier),
        })
    }))
}

pub fn panel<Asked: Plugin>(plugin: &LazyLock<Mutex<Asked>>) -> i32 {
    answer(lock(plugin).and_then(|mut plugin| {
        plugin
            .panel()
            .ok_or_else(|| Error::msg("this plugin has no panel to show"))
    }))
}

pub fn wake<Woken: Plugin>(plugin: &LazyLock<Mutex<Woken>>) -> i32 {
    answer(lock(plugin).map(|mut plugin| Awakening {
        alert: plugin.wake(),
    }))
}

fn lock<Locked>(plugin: &LazyLock<Mutex<Locked>>) -> Result<MutexGuard<'_, Locked>, Error> {
    plugin.try_lock().map_err(|_| Error::msg(UNFINISHED_CALL))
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
