use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const WASM_TARGET: &str = "wasm32-unknown-unknown";
const TALLY_PACKAGE: &str = "blossom-tally";
const TALLY_MODULE: &str = "blossom_tally.wasm";
const KERNEL_IMPORTS: &str = r#"
    (import "extism:host/env" "alloc" (func $alloc (param i64) (result i64)))
    (import "extism:host/env" "store_u8" (func $store (param i64 i32)))
    (import "extism:host/env" "output_set" (func $output (param i64 i64)))"#;

pub(crate) struct TemporaryFolder(PathBuf);

impl TemporaryFolder {
    pub(crate) fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("blossom-plugin-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn tally() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE.get_or_init(build_tally).clone()
}

pub(crate) fn assembled(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap()
}

pub(super) fn describing(escaped_output: &str) -> Vec<u8> {
    let length = escaped_output.replace("\\\"", "\"").len();
    assembled(&format!(
        r#"(module {KERNEL_IMPORTS}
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
    ))
}

pub(super) fn describing_forever() -> Vec<u8> {
    assembled(
        r#"(module
            (func (export "describe") (result i32)
                (loop $forever (br $forever))
                (i32.const 0)))"#,
    )
}

pub(super) fn growing_past_the_memory(pages: u32) -> Vec<u8> {
    assembled(&format!(
        r#"(module
            (memory 1)
            (func (export "describe") (result i32)
                (if (i32.eq (memory.grow (i32.const {pages})) (i32.const -1))
                    (then unreachable))
                (i32.const 0)))"#
    ))
}

pub(super) fn answering_with(bytes: usize) -> Vec<u8> {
    assembled(&format!(
        r#"(module {KERNEL_IMPORTS}
            (func (export "describe") (result i32)
                (call $output (call $alloc (i64.const {bytes})) (i64.const {bytes}))
                (i32.const 0)))"#
    ))
}

fn build_tally() -> Vec<u8> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| workspace.join("target"), PathBuf::from);
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--package", TALLY_PACKAGE, "--target", WASM_TARGET])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&workspace)
        .status()
        .unwrap();
    assert!(status.success(), "the sample plugin did not build");

    let module = target.join(WASM_TARGET).join("debug").join(TALLY_MODULE);
    fs::read(module).unwrap()
}
