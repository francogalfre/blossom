use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use blossom_application::plugin::{
    Access, Answer, PluginDescription, PluginFailure, PluginKind, Question,
};
use blossom_protocol::plugin::{CommandInvocation, Refusal};

use super::capabilities::{CallTime, Capabilities};
use super::clock::Clock;
use super::runtime::Runtime;
use super::script::ScriptRuntime;
use super::surroundings::Surroundings;
use super::translation;
use super::wasm::WasmRuntime;
use crate::catalog::digest;

const DESCRIBE_EXPORT: &str = "describe";
const INDICATOR_EXPORT: &str = "indicator";
const COMMAND_EXPORT: &str = "command";
const PANEL_EXPORT: &str = "panel";

pub(super) struct Sandbox {
    runtime: Box<dyn Runtime>,
    clock: Arc<dyn Clock>,
    call_time: CallTime,
    hosts: BTreeSet<String>,
}

impl Sandbox {
    pub(super) fn open(
        kind: PluginKind,
        source: Vec<u8>,
        access: &Access,
        surroundings: &Surroundings,
    ) -> Result<Self, PluginFailure> {
        let call_time: CallTime = Arc::new(Mutex::new(Err(Refusal::Failed)));
        let capabilities = Arc::new(Capabilities::new(access, surroundings, &call_time));
        let runtime: Box<dyn Runtime> = match kind {
            PluginKind::Module => Box::new(WasmRuntime::open(source, &capabilities)?),
            PluginKind::Script => Box::new(ScriptRuntime::open(source, capabilities, &call_time)?),
        };
        Ok(Self {
            runtime,
            clock: Arc::clone(&surroundings.clock),
            call_time,
            hosts: access.hosts.clone(),
        })
    }

    pub(super) fn describe(&mut self) -> Result<PluginDescription, PluginFailure> {
        translation::read(&self.call(DESCRIBE_EXPORT, &[])?)
    }

    pub(super) fn ask(&mut self, question: &Question) -> Result<Answer, PluginFailure> {
        match question {
            Question::Indicator => translation::indicator(&self.call(INDICATOR_EXPORT, &[])?),
            Question::Command(command) => {
                let invocation = serde_json::to_vec(&CommandInvocation {
                    command_identifier: command.0.clone(),
                })
                .map_err(|error| PluginFailure::Unreadable(error.to_string()))?;
                translation::command(&self.call(COMMAND_EXPORT, &invocation)?, &self.hosts)
            }
            Question::Panel => translation::panel(&self.call(PANEL_EXPORT, &[])?, &self.hosts),
        }
    }

    fn call(&mut self, export: &str, input: &[u8]) -> Result<Vec<u8>, PluginFailure> {
        *self
            .call_time
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = self.clock.now();
        self.runtime.call(export, input)
    }
}

pub(super) fn describe(
    kind: PluginKind,
    source: Vec<u8>,
) -> Result<PluginDescription, PluginFailure> {
    let digest = digest(&source);
    Sandbox::open(kind, source, &Access::default(), &Surroundings::default())?
        .describe()
        .map(|description| PluginDescription {
            digest,
            ..description
        })
}
