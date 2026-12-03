use schemars::{Schema, SchemaGenerator, json_schema};

use crate::acting::{CloseSessionResult, NewSessionResult, PromptResult};
use crate::changes::ChangesResult;
use crate::elicitation::ElicitationResult;
use crate::envelope::{Failure, Notification, Request, Response};
use crate::limits::LimitsResult;
use crate::message::{AdapterMessage, HostNotification, HostRequest};
use crate::permission::PermissionResult;
use crate::plugin::{
    CommandInvocation, CommandResult, FileContent, FileRequest, FolderContent, FolderRequest,
    HostReply, Indicator, Moment, NetworkRequest, NetworkResponse, Panel, PluginManifest,
    SettingValues,
};

pub fn schema() -> Schema {
    let mut generator = SchemaGenerator::default();
    let messages = [
        generator.subschema_for::<Request<HostRequest>>(),
        generator.subschema_for::<Notification<HostNotification>>(),
        generator.subschema_for::<Response<PermissionResult>>(),
        generator.subschema_for::<Response<ElicitationResult>>(),
        generator.subschema_for::<AdapterMessage>(),
        generator.subschema_for::<Response<NewSessionResult>>(),
        generator.subschema_for::<Response<PromptResult>>(),
        generator.subschema_for::<Response<CloseSessionResult>>(),
        generator.subschema_for::<Response<LimitsResult>>(),
        generator.subschema_for::<Response<ChangesResult>>(),
        generator.subschema_for::<Failure>(),
    ];

    let mut schema = json_schema!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Blossom adapter protocol",
        "description": "One JSON-RPC 2.0 message per line over stdio.",
        "anyOf": messages,
    });
    schema.insert("$defs".to_owned(), generator.take_definitions(true).into());
    schema
}

pub fn plugin_schema() -> Schema {
    let mut generator = SchemaGenerator::default();
    let describe = generator.subschema_for::<PluginManifest>();
    let indicator = generator.subschema_for::<Option<Indicator>>();
    let invocation = generator.subschema_for::<CommandInvocation>();
    let result = generator.subschema_for::<CommandResult>();
    let panel = generator.subschema_for::<Panel>();
    let fetch_request = generator.subschema_for::<NetworkRequest>();
    let fetch_reply = generator.subschema_for::<HostReply<NetworkResponse>>();
    let read_request = generator.subschema_for::<FileRequest>();
    let read_reply = generator.subschema_for::<HostReply<FileContent>>();
    let list_request = generator.subschema_for::<FolderRequest>();
    let list_reply = generator.subschema_for::<HostReply<FolderContent>>();
    let now_reply = generator.subschema_for::<HostReply<Moment>>();
    let settings_reply = generator.subschema_for::<HostReply<SettingValues>>();

    let mut schema = json_schema!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Blossom plugin contract",
        "description": "What each export of a plugin takes as input and returns as output, and what each function of the host does, as JSON.",
        "type": "object",
        "properties": {
            "describe": { "type": "object", "properties": { "output": describe } },
            "indicator": { "type": "object", "properties": { "output": indicator } },
            "command": {
                "type": "object",
                "properties": { "input": invocation, "output": result },
            },
            "panel": { "type": "object", "properties": { "output": panel } },
        },
        "hostFunctions": {
            "fetch": { "input": fetch_request, "output": fetch_reply },
            "read": { "input": read_request, "output": read_reply },
            "list": { "input": list_request, "output": list_reply },
            "now": { "output": now_reply },
            "settings": { "output": settings_reply },
        },
    });
    schema.insert("$defs".to_owned(), generator.take_definitions(true).into());
    schema
}
