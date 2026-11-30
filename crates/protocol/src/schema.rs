use schemars::{Schema, SchemaGenerator, json_schema};

use crate::envelope::{Request, Response};
use crate::message::{AdapterMessage, HostRequest};
use crate::permission::PermissionResult;

pub fn schema() -> Schema {
    let mut generator = SchemaGenerator::default();
    let messages = [
        generator.subschema_for::<Request<HostRequest>>(),
        generator.subschema_for::<Response<PermissionResult>>(),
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
