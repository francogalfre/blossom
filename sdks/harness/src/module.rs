use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use blossom_application::plugin::PluginKind;
use blossom_infrastructure::plugin::kind_of;

use crate::member::Member;

const WASM_TARGET: &str = "wasm32-unknown-unknown";
const PROFILE: &str = "release";
const FLAG_SEPARATOR: char = '\u{1f}';
const WORKSPACE_IN_THE_MODULE: &str = "/blossom";
const CARGO_IN_THE_MODULE: &str = "/cargo";
const TOOLCHAIN_IN_THE_MODULE: &str = "/rust";

pub(crate) fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub(crate) fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

pub(crate) fn built(package: &str) -> (Vec<u8>, PluginKind) {
    let member = Member::named(package);
    match member.module() {
        Some(module) => {
            if !module.exists() {
                build_with_turbo(package);
            }
            let bytes = fs::read(&module).unwrap_or_else(|_| {
                panic!(
                    "{} could not be read: {package} did not build with turbo, \
                     which needs bun install first",
                    module.display()
                )
            });
            (bytes, kind_of(&module))
        }
        None => (compiled(package), PluginKind::Module),
    }
}

fn build_with_turbo(package: &str) {
    let _status = Command::new("bun")
        .args(["x", "turbo", "run", "build", "--output-logs=errors-only"])
        .arg(format!("--filter={package}"))
        .current_dir(workspace())
        .status();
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
        .env(
            "CARGO_ENCODED_RUSTFLAGS",
            without_the_paths_of_this_machine(&workspace),
        )
        .current_dir(&workspace)
        .status()
        .expect("cargo could not be started");
    assert!(status.success(), "{package} did not build");

    let module = format!("{}.wasm", package.replace('-', "_"));
    fs::read(target.join(WASM_TARGET).join(PROFILE).join(module))
        .expect("the module that was built could not be read")
}

fn without_the_paths_of_this_machine(workspace: &Path) -> String {
    let workspace = workspace
        .canonicalize()
        .unwrap_or_else(|_| workspace.to_path_buf());
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".cargo")))
        .unwrap_or_default();
    [
        (cargo_home, CARGO_IN_THE_MODULE),
        (sysroot(&workspace), TOOLCHAIN_IN_THE_MODULE),
        (workspace, WORKSPACE_IN_THE_MODULE),
    ]
    .iter()
    .map(|(path, written)| format!("--remap-path-prefix={}={written}", path.display()))
    .collect::<Vec<_>>()
    .join(&FLAG_SEPARATOR.to_string())
}

fn sysroot(workspace: &Path) -> PathBuf {
    let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--print", "sysroot"])
        .current_dir(workspace)
        .output()
        .expect("rustc could not be started");
    assert!(output.status.success(), "rustc did not print its sysroot");
    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
}
