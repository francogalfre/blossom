use schemars::{Schema, SchemaGenerator, json_schema};

use crate::elicitation::ElicitationResult;
use crate::envelope::{Request, Response};
use crate::message::{AdapterMessage, HostRequest};
use crate::permission::PermissionResult;
use crate::plugin::second::{
    Alarm, Awakening, CommandResult, Indicator, KeptText, Panel, PluginManifest,
};
use crate::plugin::{
    CommandInvocation, FileContent, FileRequest, FolderContent, FolderRequest, HostReply, Moment,
    NetworkRequest, NetworkResponse, SettingValues,
};

pub fn schema() -> Schema {
    let mut generator = SchemaGenerator::default();
    let messages = [
        generator.subschema_for::<Request<HostRequest>>(),
        generator.subschema_for::<Response<PermissionResult>>(),
        generator.subschema_for::<Response<ElicitationResult>>(),
        generator.subschema_for::<AdapterMessage>(),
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
    let wake = generator.subschema_for::<Awakening>();
    let fetch_request = generator.subschema_for::<NetworkRequest>();
    let fetch_reply = generator.subschema_for::<HostReply<NetworkResponse>>();
    let read_request = generator.subschema_for::<FileRequest>();
    let read_reply = generator.subschema_for::<HostReply<FileContent>>();
    let list_request = generator.subschema_for::<FolderRequest>();
    let list_reply = generator.subschema_for::<HostReply<FolderContent>>();
    let now_reply = generator.subschema_for::<HostReply<Moment>>();
    let settings_reply = generator.subschema_for::<HostReply<SettingValues>>();
    let alarm_request = generator.subschema_for::<Alarm>();
    let alarm_reply = generator.subschema_for::<HostReply<Alarm>>();
    let remember_request = generator.subschema_for::<KeptText>();
    let kept_reply = generator.subschema_for::<HostReply<KeptText>>();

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
            "wake": { "type": "object", "properties": { "output": wake } },
        },
        "hostFunctions": {
            "fetch": { "input": fetch_request, "output": fetch_reply },
            "read": { "input": read_request, "output": read_reply },
            "list": { "input": list_request, "output": list_reply },
            "now": { "output": now_reply },
            "settings": { "output": settings_reply },
            "alarm": { "input": alarm_request, "output": alarm_reply },
            "recall": { "output": kept_reply.clone() },
            "remember": { "input": remember_request, "output": kept_reply },
        },
    });
    schema.insert("$defs".to_owned(), generator.take_definitions(true).into());
    schema
}
