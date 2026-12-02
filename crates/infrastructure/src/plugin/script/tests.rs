use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use blossom_application::plugin::{
    Access, Answer, Indicator, PluginFailure, PluginKind, Question, SettingKey,
};
use blossom_protocol::plugin::{Moment, Refusal};
use wasmparser::{Parser, Payload, TypeRef};

use super::super::capabilities::{CallTime, Capabilities};
use super::super::file::MAXIMUM_SCRIPT_SIZE;
use super::super::fixture;
use super::super::inspection;
use super::super::runtime::Runtime;
use super::super::sandbox::{self, Sandbox};
use super::super::surroundings::Surroundings;
use super::ScriptRuntime;
use super::engine::{self, ENGINE};

const MOMENT: Moment = Moment {
    seconds: 1_796_126_400,
    offset_seconds: -10_800,
};
const DESCRIBED: &str = r#"export function describe() {
    return JSON.stringify({ contractVersion: 1, displayName: "Counter", contributions: { indicator: true } });
}
"#;
const STUBBED: [(&str, &str); 12] = [
    ("env", "host_get_timezone_offset"),
    ("env", "host_interrupt"),
    ("env", "host_promise_rejection"),
    ("env", "host_module_normalize"),
    ("env", "host_module_load"),
    ("env", "host_call"),
    ("wasi_snapshot_preview1", "clock_time_get"),
    ("wasi_snapshot_preview1", "fd_close"),
    ("wasi_snapshot_preview1", "fd_fdstat_get"),
    ("wasi_snapshot_preview1", "fd_seek"),
    ("wasi_snapshot_preview1", "fd_write"),
    ("wasi_snapshot_preview1", "random_get"),
];

#[test]
fn a_script_is_described_and_keeps_what_it_remembers_between_calls() {
    let script = format!(
        "{DESCRIBED}let count = 0;\nexport function indicator() {{ count += 1; return JSON.stringify({{ label: \"Count\", value: String(count) }}); }}\n"
    );

    let description = sandbox::describe(PluginKind::Script, script.clone().into_bytes()).unwrap();
    assert_eq!(description.display_name, "Counter");
    assert!(description.contributions.has_indicator);

    let mut sandbox = opened(&script);
    for count in ["1", "2", "3"] {
        assert_eq!(
            sandbox.asked(&Question::Indicator),
            Ok(Answer::Indicator(Some(Indicator {
                label: "Count".to_owned(),
                value: count.to_owned(),
            })))
        );
    }
}

#[test]
fn only_the_engine_blossom_pins_is_inspected_with_its_own_profile() {
    assert!(matches!(
        inspection::inspect(ENGINE),
        Err(PluginFailure::Unsupported(_) | PluginFailure::TooLarge)
    ));
    assert_eq!(engine::inspect(ENGINE), Ok(()));

    let mut nearly = ENGINE.to_vec();
    let last = nearly.len() - 1;
    nearly[last] ^= 1;
    assert!(matches!(
        engine::inspect(&nearly),
        Err(PluginFailure::Unsupported(detail)) if detail.contains("not the engine")
    ));
    assert!(matches!(
        engine::inspect(&fixture::tally()),
        Err(PluginFailure::Unsupported(detail)) if detail.contains("not the engine")
    ));
    assert!(matches!(
        sandbox::describe(PluginKind::Module, ENGINE.to_vec()),
        Err(PluginFailure::Unsupported(_) | PluginFailure::TooLarge)
    ));
}

#[test]
fn the_engine_imports_only_functions_blossom_answers_without_reaching_anything() {
    let mut imports = Vec::new();
    for payload in Parser::new(0).parse_all(ENGINE) {
        if let Payload::ImportSection(section) = payload.unwrap() {
            for import in section.into_imports() {
                let import = import.unwrap();
                assert!(matches!(import.ty, TypeRef::Func(_)));
                imports.push((import.module.to_owned(), import.name.to_owned()));
            }
        }
    }
    let mut stubbed: Vec<(String, String)> = STUBBED
        .iter()
        .map(|(module, name)| ((*module).to_owned(), (*name).to_owned()))
        .collect();
    imports.sort();
    stubbed.sort();
    assert_eq!(imports, stubbed);
}

#[test]
fn the_clock_stands_still_at_the_moment_of_the_call_and_chance_is_the_same_every_time() {
    let script = r#"
        export function probe() {
            const first = Date.now();
            let spent = 0;
            for (let index = 0; index < 100000; index += 1) spent += index;
            return JSON.stringify({
                first,
                second: Date.now(),
                offset: new Date().getTimezoneOffset(),
                random: Math.random(),
                spent,
            });
        }
    "#;
    let first = answer_of(&mut runtime(script, Access::default()), "probe");
    let second = answer_of(&mut runtime(script, Access::default()), "probe");

    assert_eq!(first, second);
    assert!(first.contains(&format!("\"first\":{}000", MOMENT.seconds)));
    assert!(first.contains(&format!("\"second\":{}000", MOMENT.seconds)));
    assert!(first.contains("\"offset\":180"));
}

#[test]
fn nothing_beyond_the_language_and_the_functions_of_blossom_is_there() {
    let script = r#"
        const absent = ["fetch", "setTimeout", "setInterval", "setImmediate", "queueMicrotask",
            "require", "process", "module", "exports", "Deno", "Bun", "console", "print",
            "XMLHttpRequest", "WebSocket", "performance", "WeakRef", "FinalizationRegistry",
            "std", "os", "scriptArgs", "importScripts", "SharedArrayBuffer", "Atomics"];
        const present = absent.filter((name) => typeof globalThis[name] !== "undefined");
        const made = [];
        for (const attempt of [
            () => eval("1"),
            () => (0, eval)("1"),
            () => Function("return 1")(),
            () => new Function("return 1")(),
            () => (function () {}).constructor("return 1")(),
            () => (async function () {}).constructor("return 1"),
            () => (function* () {}).constructor("return 1"),
            () => (async function* () {}).constructor("return 1"),
            () => Reflect.construct(Object.getPrototypeOf(() => {}).constructor, ["return 1"]),
        ]) {
            try { attempt(); made.push("ran"); } catch (error) { made.push(error.name); }
        }
        let replaced = "kept";
        try { blossom.fetch = () => "{}"; } catch (error) { replaced = error.name; }
        try { globalThis.blossom = {}; } catch (error) { replaced += " " + error.name; }
        export function probe() {
            return JSON.stringify({ present, made, replaced, functions: Object.keys(blossom).sort() });
        }
    "#;
    let answer = answer_of(&mut runtime(script, Access::default()), "probe");

    assert!(
        answer.contains("\"present\":[\"queueMicrotask\",\"SharedArrayBuffer\"]"),
        "{answer}"
    );
    assert!(!answer.contains("ran"), "{answer}");
    assert!(
        answer.contains("\"replaced\":\"TypeError TypeError\""),
        "{answer}"
    );
    assert!(
        answer.contains("\"functions\":[\"alarm\",\"fetch\",\"list\",\"now\",\"read\",\"recall\",\"remember\",\"settings\"]"),
        "{answer}"
    );
}

#[test]
fn the_functions_of_blossom_answer_as_they_answer_a_module() {
    let script = r#"
        export function probe() {
            return JSON.stringify({
                now: JSON.parse(blossom.now()),
                settings: JSON.parse(blossom.settings()),
                fetched: JSON.parse(blossom.fetch(JSON.stringify({ url: "https://api.example.com/" }))),
                read: JSON.parse(blossom.read(JSON.stringify({ path: "~/.ssh/id_ed25519" }))),
            });
        }
    "#;
    let access = Access {
        settings: BTreeMap::from([(SettingKey("place".to_owned()), "Paris".to_owned())]),
        ..Access::default()
    };
    let answer = answer_of(&mut runtime(script, access), "probe");

    assert!(answer.contains(&format!(
        "\"now\":{{\"answered\":{{\"seconds\":{},\"offsetSeconds\":{}}}}}",
        MOMENT.seconds, MOMENT.offset_seconds
    )));
    assert!(answer.contains("\"settings\":{\"answered\":{\"values\":{\"place\":\"Paris\"}}}"));
    assert!(answer.contains("\"fetched\":{\"refused\":\"not_granted\"}"));
    assert!(answer.contains("\"read\":{\"refused\":\"not_granted\"}"));
}

#[test]
fn a_function_of_blossom_asked_with_something_that_is_not_text_ends_the_call() {
    for asked in [
        "blossom.fetch(42)",
        "blossom.read()",
        "blossom.list('a', 'b')",
    ] {
        let script = format!("export function probe() {{ {asked}; return '{{}}'; }}");
        let mut granted = runtime(&script, reaching());
        assert!(
            matches!(granted.call("probe", b""), Err(PluginFailure::Unreadable(detail)) if detail.contains("something other than")),
            "{asked}: {:?}",
            runtime(&script, reaching()).call("probe", b"")
        );
    }
    let script = "export function probe() { blossom.fetch('not json'); return '{}'; }";
    assert!(matches!(
        runtime(script, reaching()).call("probe", b""),
        Err(PluginFailure::Unreadable(_))
    ));
}

#[test]
fn a_script_that_never_stops_is_cut_off_within_its_limits() {
    for endless in [
        "for (;;) {}",
        "while (true) { JSON.parse(JSON.stringify({ a: [1, 2, 3] })); }",
        "const again = () => Promise.resolve().then(again); again(); for (;;) {}",
    ] {
        let script = format!("{DESCRIBED}export function indicator() {{ {endless} }}");
        let started = Instant::now();
        assert_eq!(
            opened(&script).asked(&Question::Indicator),
            Err(PluginFailure::Exhausted),
            "{endless}"
        );
        assert!(started.elapsed() < Duration::from_secs(10), "{endless}");
    }
}

#[test]
fn a_script_that_waits_on_a_function_of_blossom_is_cut_off_by_the_clock() {
    let script = format!(
        "{DESCRIBED}export function indicator() {{ for (;;) blossom.list(JSON.stringify({{ path: '~/' }})); }}"
    );
    let started = Instant::now();
    assert_eq!(
        opened(&script).asked(&Question::Indicator),
        Err(PluginFailure::Exhausted)
    );
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_script_that_recurses_or_allocates_without_end_fails_and_the_next_one_runs() {
    for endless in [
        "const deeper = (depth) => deeper(depth + 1) + 1; return String(deeper(0));",
        "const kept = []; for (;;) kept.push('x'.repeat(1024) + kept.length);",
        "let text = 'x'; for (;;) text += text;",
        "const kept = []; for (;;) kept.push(new ArrayBuffer(1 << 20));",
        "return 'x'.repeat(1 << 30);",
    ] {
        let script = format!("{DESCRIBED}export function indicator() {{ {endless} }}");
        let failure = opened(&script).asked(&Question::Indicator);
        assert!(
            matches!(
                failure,
                Err(PluginFailure::Exhausted | PluginFailure::Unreadable(_))
            ),
            "{endless}: {failure:?}"
        );
    }
    let counting = format!(
        "{DESCRIBED}export function indicator() {{ return JSON.stringify({{ label: 'Count', value: '1' }}); }}"
    );
    assert!(opened(&counting).asked(&Question::Indicator).is_ok());
}

#[test]
fn going_deeper_than_the_stack_of_the_engine_throws_an_error_the_script_can_catch() {
    let script = r#"
        const caught = (work) => { try { work(); return "ran"; } catch (error) { return error.name; } };
        export function probe() {
            let nested = [];
            for (let index = 0; index < 100000; index += 1) nested = [nested];
            const deeper = (depth) => deeper(depth + 1) + 1;
            return [
                caught(() => deeper(0)),
                caught(() => JSON.parse("[".repeat(100000) + "]".repeat(100000))),
                caught(() => JSON.parse('{"a":'.repeat(100000) + "1" + "}".repeat(100000))),
                caught(() => JSON.stringify(nested)),
                caught(() => JSON.parse("[".repeat(500) + "]".repeat(500))),
            ].join(" ");
        }
    "#;
    assert_eq!(
        answer_of(&mut runtime(script, Access::default()), "probe"),
        "RangeError RangeError RangeError RangeError ran"
    );
}

#[test]
fn a_script_holds_no_more_memory_than_a_module_and_is_not_asked_again_once_cut_off() {
    let script = "let calls = 0;\nexport function probe(input) { calls += 1; const kept = []; for (let index = 0; index < Number(input); index += 1) kept.push(new ArrayBuffer(1 << 20)); return String(calls); }";
    let mut holding = runtime(script, Access::default());
    assert_eq!(holding.call("probe", b"14").unwrap(), b"1");
    assert_eq!(holding.call("probe", b"16"), Err(PluginFailure::Exhausted));
    assert!(matches!(
        holding.call("probe", b"0"),
        Err(PluginFailure::Unreadable(detail)) if detail.contains("cut off")
    ));

    let looping = "let calls = 0;\nexport function probe() { calls += 1; if (calls === 1) for (;;) {} return String(calls); }";
    let mut looping = runtime(looping, Access::default());
    assert_eq!(looping.call("probe", b""), Err(PluginFailure::Exhausted));
    assert!(matches!(
        looping.call("probe", b""),
        Err(PluginFailure::Unreadable(_))
    ));
}

#[test]
fn an_answer_past_its_size_is_refused_without_being_read() {
    let script =
        format!("{DESCRIBED}export function indicator() {{ return ' '.repeat(1 << 22); }}");
    assert!(matches!(
        opened(&script).asked(&Question::Indicator),
        Err(PluginFailure::Invalid(detail)) if detail.contains("longer than")
    ));
}

#[test]
fn a_script_that_throws_or_answers_with_no_text_says_so() {
    for (export, expected) in [
        (
            "export function describe() { throw new TypeError('no manifest'); }",
            "describe threw TypeError: no manifest",
        ),
        (
            "export function describe() { throw 'a string'; }",
            "describe threw a string",
        ),
        (
            "export function describe() { throw { name: 'Odd', get message() { throw 1; } }; }",
            "describe threw Odd",
        ),
        (
            "throw new Error('at once');",
            "it threw while it ran: Error: at once",
        ),
        ("export const describe = 3;", "no function named describe"),
        ("export function other() {}", "no function named describe"),
        (
            "export function describe( {",
            "it does not run: SyntaxError",
        ),
        ("import other from 'other';", "it does not run"),
        ("await new Promise(() => {});", "nothing ever comes"),
    ] {
        let failure = sandbox::describe(PluginKind::Script, export.as_bytes().to_vec());
        assert!(
            matches!(&failure, Err(PluginFailure::Unreadable(detail)) if detail.contains(expected)),
            "{export}: {failure:?}"
        );
    }
    assert!(matches!(
        sandbox::describe(PluginKind::Script, b"export function describe() { return { contractVersion: 1 }; }".to_vec()),
        Err(PluginFailure::Invalid(detail)) if detail.contains("not text")
    ));
}

#[test]
fn a_polluted_language_stays_inside_its_plugin() {
    let polluting = r#"
        Object.prototype.toJSON = () => "polluted";
        Array.prototype.push = () => { throw new Error("polluted"); };
        String.prototype.toString = () => "polluted";
        JSON.stringify = () => "polluted";
        JSON.parse = () => ({ polluted: true });
        Object.defineProperty(Object.prototype, "then", { get() { throw new Error("polluted"); } });
        export function probe() { return blossom.now(); }
    "#;
    let answer = answer_of(&mut runtime(polluting, Access::default()), "probe");
    assert!(answer.starts_with("{\"answered\":{\"seconds\":"));

    let clean = "export function probe() { return JSON.stringify({ toJSON: typeof ({}).toJSON, then: typeof ({}).then }); }";
    assert_eq!(
        answer_of(&mut runtime(clean, Access::default()), "probe"),
        "{\"toJSON\":\"undefined\",\"then\":\"undefined\"}"
    );
}

#[test]
fn a_script_that_is_not_text_or_too_large_is_refused_before_it_runs() {
    for (script, expected) in [
        (b"\0asm\x01\0\0\0".to_vec(), "control character"),
        (vec![0xff, 0xfe], "not text"),
        (
            b"export function describe() {}\x07".to_vec(),
            "control character",
        ),
    ] {
        assert!(
            matches!(
                sandbox::describe(PluginKind::Script, script),
                Err(PluginFailure::Unreadable(detail)) if detail.contains(expected)
            ),
            "{expected}"
        );
    }
    assert_eq!(
        sandbox::describe(
            PluginKind::Script,
            vec![b' '; MAXIMUM_SCRIPT_SIZE as usize + 1]
        ),
        Err(PluginFailure::TooLarge)
    );
}

fn opened(script: &str) -> Sandbox {
    Sandbox::open(
        PluginKind::Script,
        script.as_bytes().to_vec(),
        &Access::default(),
        &Surroundings::default(),
    )
    .unwrap()
}

fn runtime(script: &str, access: Access) -> ScriptRuntime {
    let call_time: CallTime = Arc::new(Mutex::new(Ok::<Moment, Refusal>(MOMENT)));
    let capabilities = Arc::new(Capabilities::new(
        &access,
        &Surroundings::default(),
        &call_time,
    ));
    ScriptRuntime::open(script.as_bytes().to_vec(), capabilities, &call_time).unwrap()
}

fn reaching() -> Access {
    Access {
        hosts: ["api.example.com".to_owned()].into(),
        paths: ["~/notes".to_owned()].into(),
        ..Access::default()
    }
}

fn answer_of(runtime: &mut ScriptRuntime, export: &str) -> String {
    String::from_utf8(runtime.call(export, b"").unwrap()).unwrap()
}
