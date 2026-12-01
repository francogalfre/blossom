use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::member::Member;

const WASM_TARGET: &str = "wasm32-unknown-unknown";
const PROFILE: &str = "release";

pub(crate) fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub(crate) fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

pub(crate) fn built(package: &str) -> Vec<u8> {
    match Member::named(package).module() {
        Some(module) => fs::read(&module).unwrap_or_else(|_| {
            panic!(
                "{} could not be read: build {package} with bun run build first",
                module.display()
            )
        }),
        None => compiled(package),
    }
}

fn compiled(package: &str) -> Vec<u8> {
    let workspace = workspace();
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| workspace.join("target"), PathBuf::from);
    let status = Command::new(cargo())
        .args(["build", "--package", package, "--target", WASM_TARGET])
        .args(["--profile", PROFILE])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&workspace)
        .status()
        .expect("cargo could not be started");
    assert!(status.success(), "{package} did not build");

    let module = format!("{}.wasm", package.replace('-', "_"));
    fs::read(target.join(WASM_TARGET).join(PROFILE).join(module))
        .expect("the module that was built could not be read")
}
