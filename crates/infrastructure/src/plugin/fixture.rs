use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Answer, PluginDescription, PluginFailure, PluginIdentifier, PluginReport, Question,
};
use blossom_application::ports::EventSink;

const WASM_TARGET: &str = "wasm32-unknown-unknown";
const TALLY_PACKAGE: &str = "blossom-tally";
const TALLY_MODULE: &str = "blossom_tally.wasm";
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

const PATIENCE: Duration = Duration::from_secs(60);

pub(crate) struct TemporaryFolder(PathBuf);

pub(super) struct Reports(Receiver<PluginReport>);

pub(super) enum Export<'answer> {
    Answering(&'answer str),
    Marking(&'answer str),
    TrappingOnceMarked(&'answer str),
    Forever,
    Trapping,
}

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

impl Reports {
    pub(super) fn next(&self) -> PluginReport {
        self.0
            .recv_timeout(PATIENCE)
            .expect("the host reported nothing")
    }

    pub(super) fn within(&self, time: Duration) -> Option<PluginReport> {
        self.0.recv_timeout(time).ok()
    }

    pub(super) fn described(
        &self,
        count: usize,
    ) -> BTreeMap<PluginIdentifier, Result<PluginDescription, PluginFailure>> {
        (0..count)
            .map(|_| match self.next() {
                PluginReport::Described {
                    identifier,
                    outcome,
                } => (identifier, outcome),
                other => panic!("the host reported {other:?}"),
            })
            .collect()
    }

    pub(super) fn answer(&self) -> (PluginIdentifier, Question, Result<Answer, PluginFailure>) {
        match self.next() {
            PluginReport::Answered {
                identifier,
                question,
                outcome,
                ..
            } => (identifier, question, outcome),
            other => panic!("the host reported {other:?}"),
        }
    }
}

pub(super) fn listening() -> (EventSink, Reports) {
    let (sender, receiver) = mpsc::channel();
    let sink: EventSink = Arc::new(move |event| {
        if let Event::PluginReported(report) = event {
            let _ = sender.send(report);
        }
    });
    (sink, Reports(receiver))
}

pub(super) fn named(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

pub(super) fn tally() -> Vec<u8> {
    static MODULE: OnceLock<Vec<u8>> = OnceLock::new();
    MODULE.get_or_init(build_tally).clone()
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
