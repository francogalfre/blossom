use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const WASM_TARGET: &str = "wasm32-unknown-unknown";
const TALLY_PACKAGE: &str = "blossom-tally";
const TALLY_MODULE: &str = "blossom_tally.wasm";

pub(super) struct TemporaryFolder(PathBuf);

impl TemporaryFolder {
    pub(super) fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("blossom-plugin-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    pub(super) fn module(&self, name: &str, text: &str) -> PathBuf {
        let module = self.0.join(name).with_extension("wasm");
        fs::write(&module, text).unwrap();
        module
    }
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn tally() -> PathBuf {
    static MODULE: OnceLock<PathBuf> = OnceLock::new();
    MODULE.get_or_init(build_tally).clone()
}

pub(super) fn describing(escaped_output: &str) -> String {
    let length = escaped_output.replace("\\\"", "\"").len();
    format!(
        r#"(module
            (import "extism:host/env" "alloc" (func $alloc (param i64) (result i64)))
            (import "extism:host/env" "store_u8" (func $store (param i64 i32)))
            (import "extism:host/env" "output_set" (func $output (param i64 i64)))
            (memory 1)
            (data (i32.const 0) "{escaped_output}")
            (func (export "describe") (result i32)
                (local $block i64)
                (local $index i32)
                (local.set $block (call $alloc (i64.const {length})))
                (block $copied
                    (loop $copy
                        (br_if $copied (i32.ge_u (local.get $index) (i32.const {length})))
                        (call $store
                            (i64.add (local.get $block) (i64.extend_i32_u (local.get $index)))
                            (i32.load8_u (local.get $index)))
                        (local.set $index (i32.add (local.get $index) (i32.const 1)))
                        (br $copy)))
                (call $output (local.get $block) (i64.const {length}))
                (i32.const 0)))"#
    )
}

fn build_tally() -> PathBuf {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = workspace.join("target");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--package", TALLY_PACKAGE, "--target", WASM_TARGET])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&workspace)
        .status()
        .unwrap();
    assert!(status.success(), "the sample plugin did not build");

    target.join(WASM_TARGET).join("debug").join(TALLY_MODULE)
}
