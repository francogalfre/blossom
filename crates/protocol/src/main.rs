#![deny(unused, dead_code)]

use std::path::Path;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let Some(destination) = env::args().nth(1) else {
        return Err(io::Error::other("usage: blossom-protocol <destination>"));
    };

    if let Some(folder) = Path::new(&destination).parent() {
        fs::create_dir_all(folder)?;
    }
    let document = serde_json::to_string_pretty(&blossom_protocol::schema())?;
    fs::write(destination, document + "\n")
}
