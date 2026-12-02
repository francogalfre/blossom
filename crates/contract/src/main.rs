#![deny(unused, dead_code)]

use std::path::Path;
use std::{env, fs, io};

const PLUGIN_FILE: &str = "plugin.json";

fn main() -> io::Result<()> {
    let Some(folder) = env::args().nth(1) else {
        return Err(io::Error::other("usage: blossom-contract <folder>"));
    };
    let folder = Path::new(&folder);

    fs::create_dir_all(folder)?;
    let document = serde_json::to_string_pretty(&blossom_contract::plugin_schema())?;
    fs::write(folder.join(PLUGIN_FILE), document + "\n")
}
