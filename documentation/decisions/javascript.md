# A plugin in JavaScript runs in one engine that Blossom brings

**Status:** accepted

## Context

[../roadmap/typescript.md](../roadmap/typescript.md) measured JavaScript inside WebAssembly and left it unbuilt: the JavaScript kit of Extism puts an interpreter into every plugin, and loading such a module would mean relaxing the inspection of the host, which every module goes through, also one the user picks from a file nobody reviewed. It also needs a binary from GitHub to build. AssemblyScript was built instead, and it is not JavaScript: no `any`, no closures, no JSON, no package of npm. The maintainer decided that a plugin may be written in JavaScript, since a plugin reaches users through the catalog only after it is merged into this repository. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

**Blossom brings the engine; a plugin brings its code.** A plugin in JavaScript is one file, `<identifier>.js`, an ES module that exports `describe`, `indicator`, `command` and `panel`, each taking and returning text, the same JSON as the exports of a module. The engine is QuickJS-NG built for WASI, the file `quickjs.wasm` of the npm package `quickjs-wasi` 3.7.0, a development dependency of `crates/infrastructure` pinned to that version by `bun.lock` and to its SHA-256 by `ENGINE_DIGEST`, and compiled into Blossom with `include_bytes!`. No binary comes from anywhere else, nothing is installed and nothing runs at installation.

**The relaxations are the engine's alone, by its hash.** The engine goes through the same inspection as a module, with a profile of its own that `engine::inspect` grants only to bytes whose SHA-256 is `ENGINE_DIGEST`: one table without a maximum, nesting of 259 blocks instead of 256, and the export `_initialize`, which the host calls itself, within limits, before the engine sees any plugin. Every other rule holds for it. A module from a file or from the catalog is inspected as before, whatever its bytes; the engine itself, picked as a `.wasm`, is refused like any module that breaks the rules.

**The engine gets nothing a module does not.** It imports six functions of WASI and six of its own; the host answers each and nothing else links:

| Import | Answers |
|---|---|
| `clock_time_get` | The moment the host read when the call started, the one `now` tells, for every clock: `Date` stands still within a call, in whole seconds, and is 1970 outside one |
| `random_get` | Zeros. `Math.random` is seeded once from that clock when the engine starts, so its sequence is the same in every instance |
| `fd_write` | Says it wrote everything and keeps nothing |
| `fd_seek`, `fd_close`, `fd_fdstat_get` | `EBADF`: there is no file |
| `host_get_timezone_offset` | The offset of that same moment |
| `host_interrupt` | 0; the time limit is the host's |
| `host_module_normalize`, `host_module_load` | Nothing, so `import` of another module fails |
| `host_promise_rejection` | Frees the two values |
| `host_call` | The five functions of the host, `fetch`, `read`, `list`, `now` and `settings`, through the same code that answers a module, with the same refusals |

No standard input, no environment, no arguments, no file, no socket.

**The same limits.** A plugin in JavaScript runs on wasmtime, the runtime of Extism, with the same configuration and the same constants: 2 seconds a call, 2 000 000 000 units of fuel, 256 pages of memory in all, what the engine holds once started included, 64 KiB an answer. The host does not run the engine through Extism, because a function of the host in Extism reaches only the memory of its kernel and the engine needs one that reads its own; so the host drives the C API the engine exports, `qjs_eval`, `qjs_call` and the rest, from Rust. Time is bounded by the epoch of wasmtime and a watchdog thread per call that ends with the call. The stack of JavaScript is held at 24 KiB, so recursion and deep JSON throw a `RangeError` the script can catch before the stack of WebAssembly, 512 KiB as for a module, runs out.

**The engine is compiled once, a plugin is evaluated in every instance.** The host compiles the engine the first time a plugin in JavaScript is described, and keeps it for the life of Blossom; each plugin gets its own instance. The script runs within the limits of the first call, as the start function of a plugin in AssemblyScript does. The instance stays while the module would, so a plugin remembers between calls as one in Rust does, and is thrown away after a failure or a change of scope.

**What the language keeps.** Everything of ECMAScript QuickJS-NG has, but `eval`, `Function` and the constructors of functions, which throw: the code of a plugin is its file, never text it reads or downloads. `performance` and `WeakRef` are left out. There is no `fetch` of the browser, no timer, no `console`, no module of Node; only the global `blossom`, frozen, with the five functions.

**A script is inspected cheaply.** It must be UTF-8, 4 MiB at most and hold no control character but tabs and line ends. Nothing more is read: what keeps a plugin in bounds is the sandbox, not an analysis of JavaScript.

**Whole numbers.** The contract carries whole numbers of 64 bits; JavaScript holds them exactly up to 2^53 − 1. The SDK refuses to send a number that is not a whole number from 0 to 2^53 − 1, rather than send another one. The host reads any number as it reads one from a module.

## Consequences

- A plugin can be written in JavaScript or TypeScript with closures, `any`, classes, JSON and the pure packages of npm a bundle can hold; it does what a plugin in Rust does and nothing more.
- Blossom grows by the engine, about 640 KB, and the first plugin in JavaScript described in a run costs the compilation of the engine once.
- A call of a plugin in JavaScript does more work than the same call in Rust, and recursion stops at about 90 calls of JavaScript.
- `Math.random` gives the same numbers in every instance, and `Date` the time of the call, in whole seconds.
- Updating the engine is a change of `quickjs-wasi` in `crates/infrastructure/package.json`, of `bun.lock` and of `ENGINE_DIGEST`, with the inspection, the stubs and the tests of `crates/infrastructure/src/plugin/script` run again: its imports must stay the twelve above.
- Rejected: an interpreter inside each plugin, the kit of Extism or Javy, which would relax the inspection of every module and needs a binary from GitHub.
- Rejected: relaxing the inspection only for modules of the catalog, which would make the signature of the index decide what code the host compiles.
- Rejected: WASI from wasmtime, which would give a real clock, randomness and the standard streams.
- Rejected: a snapshot of an engine already started: starting one takes under a millisecond.
