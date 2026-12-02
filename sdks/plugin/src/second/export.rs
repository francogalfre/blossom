use std::sync::{LazyLock, Mutex};

use blossom_protocol::plugin::CommandInvocation;
use blossom_protocol::plugin::second::{Awakening, CommandResult};
use extism_pdk::{Error, Json};

use super::Plugin;
use crate::export::{answer, lock};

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
