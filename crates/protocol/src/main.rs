#![deny(unused, dead_code)]

use std::path::Path;
use std::{env, fs, io};

use schemars::Schema;

const PROTOCOL_FILE: &str = "schema.json";
const PLUGIN_FILE: &str = "plugin.json";

fn main() -> io::Result<()> {
    let Some(folder) = env::args().nth(1) else {
        return Err(io::Error::other("usage: blossom-protocol <folder>"));
    };
    let folder = Path::new(&folder);

    fs::create_dir_all(folder)?;
    write(&folder.join(PROTOCOL_FILE), &blossom_protocol::schema())?;
    write(
        &folder.join(PLUGIN_FILE),
        &blossom_protocol::plugin_schema(),
    )
}

fn write(destination: &Path, schema: &Schema) -> io::Result<()> {
    let document = serde_json::to_string_pretty(schema)?;
    fs::write(destination, document + "\n")
}
