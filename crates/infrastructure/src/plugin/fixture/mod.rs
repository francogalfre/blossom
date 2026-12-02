mod export;
mod folder;
mod reports;

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use blossom_application::plugin::PluginIdentifier;

pub(super) use export::Export;
pub(crate) use folder::TemporaryFolder;
pub(super) use reports::{Reports, listening};

const WASM_TARGET: &str = "wasm32-unknown-unknown";
const OPTIMIZED: (&str, &str) = ("release", "release");
const UNOPTIMIZED: (&str, &str) = ("dev", "debug");
const TALLY_PACKAGE: &str = "blossom-tally";
const TALLY_MODULE: &str = "blossom_tally.wasm";
const PROBE_PACKAGE: &str = "blossom-probe";
const PROBE_MODULE: &str = "blossom_probe.wasm";
const KEYED_PACKAGE: &str = "blossom-keyed";
const KEYED_MODULE: &str = "blossom_keyed.wasm";
const WAKING_PACKAGE: &str = "blossom-waking";
const WAKING_MODULE: &str = "blossom_waking.wasm";
const KERNEL_IMPORTS: &str = r#"
    (import "extism:host/env" "alloc" (func $alloc (param i64) (result i64)))
    (import "extism:host/env" "store_u8" (func $store (param i64 i32)))
    (import "extism:host/env" "output_set" (func $output (param i64 i64)))"#;
const ANSWER_FUNCTION: &str = r#"
    (func $answer (param $offset i32) (param $length i32)
        (local $block i64)
        (local $index i32)
        (local.set $block (call $alloc (i64.extend_i32_u (local.get $length))))
        (block $copied
            (loop $copy
                (br_if $copied (i32.ge_u (local.get $index) (local.get $length)))
                (call $store
                    (i64.add (local.get $block) (i64.extend_i32_u (local.get $index)))
                    (i32.load8_u (i32.add (local.get $offset) (local.get $index))))
                (local.set $index (i32.add (local.get $index) (i32.const 1)))
                (br $copy)))
        (call $output (local.get $block) (i64.extend_i32_u (local.get $length))))"#;

pub(super) fn named(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

pub(super) fn tally() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE
        .get_or_init(|| build(TALLY_PACKAGE, TALLY_MODULE, OPTIMIZED))
        .clone()
}

pub(super) fn unoptimized_tally() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE
        .get_or_init(|| build(TALLY_PACKAGE, TALLY_MODULE, UNOPTIMIZED))
        .clone()
}

pub(super) fn probe() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE
        .get_or_init(|| build(PROBE_PACKAGE, PROBE_MODULE, OPTIMIZED))
        .clone()
}

pub(super) fn keyed() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE
        .get_or_init(|| build(KEYED_PACKAGE, KEYED_MODULE, OPTIMIZED))
        .clone()
}

pub(super) fn waking() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE
        .get_or_init(|| build(WAKING_PACKAGE, WAKING_MODULE, OPTIMIZED))
        .clone()
}

pub(crate) fn assembled(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap()
}

pub(super) fn exporting(exports: &[(&str, Export)]) -> Vec<u8> {
    let mut data = String::new();
    let mut functions = String::new();
    let mut offset = 0;
    for (name, export) in exports {
        let mut answering = |answer: &str| {
            let length = answer.len();
            let _ = write!(data, "(data (i32.const {offset}) \"{}\")", escaped(answer));
            let body = format!("(call $answer (i32.const {offset}) (i32.const {length}))");
            offset += length;
            body
        };
        let body = match export {
            Export::Answering(answer) => answering(answer),
            Export::Marking(answer) => {
                format!("(global.set $marked (i32.const 1)) {}", answering(answer))
            }
            Export::TrappingOnceMarked(answer) => format!(
                "(if (global.get $marked) (then unreachable)) {}",
                answering(answer)
            ),
            Export::Forever => "(loop $forever (br $forever))".to_owned(),
            Export::Trapping => "unreachable".to_owned(),
        };
        let _ = write!(
            functions,
            "(func (export \"{name}\") (result i32) {body} (i32.const 0))"
        );
    }
    assembled(&format!(
        "(module {KERNEL_IMPORTS} (memory 1) (global $marked (mut i32) (i32.const 0)) {data} {ANSWER_FUNCTION} {functions})"
    ))
}

pub(super) fn describing(manifest: &str) -> Vec<u8> {
    exporting(&[("describe", Export::Answering(manifest))])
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

fn escaped(text: &str) -> String {
    text.bytes().fold(String::new(), |mut escaped, byte| {
        let _ = write!(escaped, "\\{byte:02x}");
        escaped
    })
}

fn build(package: &str, module: &str, (profile, folder): (&str, &str)) -> Vec<u8> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| workspace.join("target"), PathBuf::from);
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--package", package, "--target", WASM_TARGET])
        .args(["--profile", profile])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&workspace)
        .status()
        .unwrap();
    assert!(status.success(), "{package} did not build");

    let module = target.join(WASM_TARGET).join(folder).join(module);
    fs::read(module).unwrap()
}
