# Plugins in TypeScript

Studied before building, then path B built, then path A built in another form: the engine is Blossom's, not each plugin's. Part of phase 9, [plugins.md](plugins.md).

## Goal

Someone who writes TypeScript and not Rust can write a plugin, test it through the real host and install it, with the same contract, the same permissions and the same battery as a plugin in Rust, and without the host accepting anything it refuses today.

## The constraint

The host is Extism on wasmtime, and it reads every module before the runtime sees it; see "Loading" in [../architecture/plugins.md](../architecture/plugins.md). What decides between the paths below is that inspection, the limits of a call and the absence of WASI:

- only functions imported, no start function and no export named `_start`, `_initialize`, `__wasm_call_ctors` or `hs_init`;
- valid WebAssembly 2 without exceptions, tail calls, garbage collection, threads, 64 bit memory or several memories, no function or block that returns several values, no instruction on a table, and every table with a maximum of 65 536 at most;
- 32 MiB of file, 16 384 functions, 4 MiB of code, no function past 64 KiB, 512 locals or 256 blocks nested, and a cost to compile of 64 MiB at most;
- 256 pages of memory to start, and in a call 2 seconds, 2 000 000 000 units of fuel and 16 MiB of memory;
- no WASI: a module gets the functions of the Extism kernel, `fetch`, `read`, `list`, `now` and `settings`, and nothing else.

## How it was measured

Every number marked *measured* comes from one Apple silicon laptop under heavy load from other work, a load average between 20 and 60, so times are comparable within one row of runs and not across them.

- **The verdict of the host** is what the real `ExtismPluginHost` answered when it described the module: a throwaway program loaded each file through the host, as `sdks/harness` does, timed the description, the first call and the median of thirty calls of `indicator`, and was deleted.
- **The shape of a module** (functions, code, the largest function, the deepest nesting and the cost to compile) was read with a throwaway copy of the formula of `crates/infrastructure/src/plugin/inspection.rs` on `wasmparser` 0.258, the version the host uses; the host gives no detail for `too large`, so this copy says which limit and by how much. The host itself was not changed.
- **The time to compile** is wasmtime 49.0.7, the version of the host, with one function at a time, fuel and epochs on, as the host configures it, the median of three.

Nothing was installed globally and no binary or install script was downloaded or run. Packages came from the registry of npm into a scratch folder outside the repository.

## A. JavaScript inside WebAssembly

The [JavaScript kit of Extism](https://github.com/extism/js-pdk) compiles a script with `extism-js`: it snapshots QuickJS-ng with the script loaded, through Wizer, and merges it with a generated shim. Version 1.7.0 was released on 2026-08-17.

What its source and its documentation say, read at the tag `v1.7.0`:

- `extism-js` is a binary of 5.4 to 6.9 MB compressed, published as a GitHub release and installed with `install.sh`; the npm package `@extism/js-pdk` holds only types. It runs `wasm-merge` and `wasm-opt` of Binaryen, which must be on the `PATH` (`crates/cli/src/main.rs`, `crates/cli/src/opt.rs`). Building the engine from source needs the WASI SDK, downloaded by `install-wasi-sdk.sh` (`Makefile`).
- The engine is built for `wasm32-wasip1` and depends on `getrandom` and on the clock of `chrono` (`crates/core/Cargo.toml`); the README says "`--wasi` is currently required for all JavaScript plug-ins".
- The shim declares a table of functions with no maximum, `maximum: None`, and calls the functions of the host through it with `call_indirect` (`crates/cli/src/shims.rs`).

Running `extism-js` needs that binary, so no module of the kit itself was built. The engine it embeds was measured instead, from `quickjs-wasi` 3.7.1 on npm, QuickJS-NG built for WASI by Vercel Labs: not the module the kit makes, but the same engine, before Wizer, the prelude of the kit and its shim are added.

| QuickJS-NG for WASI | Measured |
|---|---|
| File | 639 102 bytes, 1 708 functions, 510 875 bytes of code |
| Largest function | 37 405 bytes, within 64 KiB |
| Deepest nesting | 259 blocks, past 256: `too large` |
| Cost to compile | 40 MiB of 64; its costliest function alone, 22 MiB |
| Imports | six of WASI (`clock_time_get`, `random_get`, `fd_write`, `fd_seek`, `fd_close`, `fd_fdstat_get`) and six of its own embedder |
| Exports | `_initialize`, and its table |
| Memory | 18 pages to start, within 256 |
| Verdict of the host | `unsupported`: a table without a small maximum; with a maximum written into a copy and `_initialize` renamed, `too large` (the nesting) |
| Time to compile | 4.9 s, against 1.0 to 1.6 s for `plugins/status` and the template in Rust and 0.03 s for a module in AssemblyScript, in the same run |

Supposed, not measured: the module the kit makes is larger than the engine alone, since it adds the prelude of the kit (`fetch`, `TextEncoder`, `crypto` and more, `crates/core/src/prelude`), the Rust of `rquickjs` and a snapshot of the memory, so its cost and its memory are higher than in the table; a call that only builds a small JSON costs QuickJS hundreds of instructions of WebAssembly per operation of JavaScript, well within 2 000 000 000 units of fuel, and parsing an answer of 1 MiB costs much more than in compiled code.

What the host would have to accept, each a decision of security for the maintainer, none taken here:

| Relaxation | Why the kit needs it | What security loses |
|---|---|---|
| Link WASI | The engine imports it and will not link without it | A plugin gains a real clock, against "the time stands still within a call" of [../decisions/clock.md](../decisions/clock.md), so it can time the host; randomness, which breaks the premise of the battery that two runs of the same scenario give the same answers ([../decisions/conformance.md](../decisions/conformance.md)); and writing to the standard output and error of Blossom. Linking WASI functions that answer with a fixed time, zeros and nothing written keeps the premises, but is a second implementation of WASI to keep in the host. |
| Accept a table with no maximum | The shim declares one | Little by itself: a table that grows is bounded by memory; but the rule exists so that no module asks the runtime for an unbounded structure. A build step could write a maximum instead, without the host. |
| Accept `_initialize`, or call it | A WASI reactor exports it | Code would run when the module is set up, before any call and outside the limits of one; the snapshot of Wizer may already have run it, which was not verified. |
| Raise the nesting past 256 | The interpreter of QuickJS-NG nests 259 | The cost to compile counts the cube of the nesting, so 512 would allow a function eight times as costly in that term; the inspection keeps compiling bounded, since it cannot be interrupted. |
| A larger budget to compile, or a cache | 40 MiB of 64 for the engine alone; about five seconds of one core at every start and after every failure | Each module that is described delays the others; 64 of them multiply it. A cache on disk is code the host did not just inspect. |

## B. AssemblyScript

[AssemblyScript](https://www.assemblyscript.org) is a language with the syntax of TypeScript that compiles straight to WebAssembly, with no interpreter. Version 0.28.21 was published on npm on 2026-11-29 by its project, with Binaryen as its only large dependency, also on npm; the repository was pushed to on 2026-12-01.

| A plugin of two exports in AssemblyScript | Measured |
|---|---|
| File, with the incremental garbage collector | 6 429 bytes, 16 functions, the largest 1 177 bytes, cost to compile under 1 MiB, nesting 10 |
| Imports | three functions of the Extism kernel, declared by the plugin |
| Verdict of the host, as `asc` writes it | `unsupported`: "it has a function that runs when it starts". AssemblyScript sets up its runtime and every value at the top of a file in a start function, with any of its three runtimes. |
| Verdict of the host after a build step moves that start function into the first call of each export | loaded; described in 17 ms and answered in a median of 17 µs, against 155 ms and 17 µs for the template in Rust in the same run |
| Time to compile | 0.03 s |

The build step uses Binaryen, which the compiler already brings: it removes the start section and calls the former start function once, at the head of the first export the host calls, within the limits of that call. Nothing runs before a call, which is what the inspection asks for; the host stays as it is.

**The kit of Extism.** `@extism/as-pdk` 1.0.0 is the official kit, published on 2024-02-29, its repository last pushed to on 2024-10-22, and it was written for AssemblyScript 0.27. Read in its source (`lib/pdk.ts`): `Host.outputString` allocates `s.length` bytes, the length of the string in UTF-16, and writes its UTF-8, so any text with a character outside ASCII is written past what it allocated, or cut; it has no way to call a function the host adds, such as `fetch`; and it frees none of the memory it allocates for keys. So a Blossom SDK in AssemblyScript declares the few functions of the kernel itself, and frees each answer of the host once read, as the SDK in Rust does since the `host_fn` macro of the Rust kit was found to free none (`sdks/plugin/src/reply.rs`, and the end of "Permissions" in [../architecture/plugins.md](../architecture/plugins.md)); it depends on no kit.

**What someone coming from TypeScript meets**, from [the status of the language](https://www.assemblyscript.org/status.html): "There is no `any` type"; "Union types are not supported yet, except for nullable class types"; "Closures (functions with a captured environment) are not yet supported"; "Throwing currently aborts the program"; no regular expressions; no standard for JSON. Numbers are typed, `i32`, `u64`, `f64`, and objects are classes. Packages of npm written for JavaScript do not compile. What works is what a plugin needs: classes, arrays, maps, strings, typed numbers, and object literals for a class.

## C. Other paths

- **Javy** of the Bytecode Alliance compiles JavaScript the same way as the kit of Extism, with QuickJS and WASI, and is distributed as a binary of 11 MB compressed in its GitHub releases; the npm package `javy-cli` is deprecated and only downloaded that binary. It meets every relaxation of A.
- **Porffor**, a compiler of JavaScript ahead of time, published on npm by its author as 0.61.13: a module that builds a small object and calls `JSON.stringify` is 34 675 bytes with no import, but the host answers `unsupported`, "a function that returns several values", and it uses exceptions, which version 2 of WebAssembly does not have. It describes itself as experimental and has no kit for Extism.
- **ComponentizeJS** of the Bytecode Alliance builds components of the component model with SpiderMonkey, which Extism does not load as plugins.

## Recommendation

Build B: an SDK in AssemblyScript, `sdks/assemblyscript`, whose types are generated from the JSON Schema of the contract, a build step that runs only the compiler of the project from npm and Binaryen, and the harness taught to load a module already built, so that the same battery and the same tests reach it. Leave A for the maintainer: it needs a binary from GitHub to build and at least the five relaxations above to load, and the first of them weakens two rules the host keeps on purpose.

## What was built

`sdks/assemblyscript`, as recommended; how to use it is "Writing it in TypeScript" in [../plugins.md](../plugins.md).

- **The SDK.** The same surface as `sdks/plugin`: the manifest, the indicator, the panel and its blocks, commands, `get` and `post` with the headers of an answer, files, folders the user chose, the clock, settings and `text.line`, and a parser of JSON. Its types are generated from `crates/protocol/generated/plugin.json` by `bun run generate`, so a change of the contract, a new block or a new field, reaches them at the next generate; a kind of value the generator does not know stops it with an error, instead of a type written wrong.
- **The build.** `blossom-assemblyscript` compiles a plugin, moves the start function into the first call of each export and refuses any import the host does not give. It uses only the compiler of the project and Binaryen, both from npm; nothing is installed globally and no binary is downloaded.
- **Memory.** Each answer of the host is copied into memory the SDK frees right after parsing, and its block in the memory of the kernel is freed at once, as `sdks/plugin` does. `sdks/assemblyscript/fixtures/memory` reads a file of 1 MiB twelve times in one call: freed, it answers; without the two frees it runs out, which was checked by removing them.
- **The harness** loads a module a Bun package already built, named under `blossom.module` of its `package.json`, and runs the battery from the command line, `cargo run --package blossom-harness --bin conform -- <package>`, for a plugin with no crate. The battery itself is the same.
- **Parity.** `plugins/status` and `plugins/manifest` are written again in `sdks/assemblyscript/examples`. `sdks/assemblyscript/parity`, now `sdks/parity`, loads each pair through the real host with the same home folder and the same recorded answers and checks that every question gets the same answer and every request is the same: the fixtures of the tests of both plugins, every scenario of those tests, and hostile input of its own, pages broken, huge, nested deep, with escapes, surrogates and text that reorders. Both examples and the template pass the battery.
- **Starting one.** `bun run plugin <name> assemblyscript` copies `sdks/assemblyscript/template`.

Measured on the examples, through a release build of the host and on a loaded laptop, the full table being in the guide: a module is about a seventh of the size of the same plugin in Rust, 38 to 42 KB against 284 to 305 KB, and is described ten times sooner, 40 to 59 ms against 646 to 781 ms, since there is less code to compile; a call does about twice the work, 26 million units of fuel against 12 million to read a file of 1 MiB, and a little more time, 35 to 74 µs against 24 to 43 µs for an indicator.

**Where they differ.** The parser of the SDK reads a key written twice as its last value and reads an object only from `{…}`, where `serde_json` refuses the first and reads a struct from an array as well; the parity tests leave those two cases out. Text that is not valid UTF-16 in AssemblyScript, a lone surrogate, is written as U+FFFD. A call of a plugin in AssemblyScript reaches the limits of a call sooner on large input.

**Published since.** The catalog of the repository, `apps/catalog`, ran `cargo test` on every plugin it published, so it could not publish a plugin in AssemblyScript. It now builds and tests a Bun package with the `build` and `test` scripts of its `package.json`; see [catalog.md](catalog.md).

## A, built with the engine in Blossom

The question this page left open, whether the host should accept JavaScript run by an interpreter, is answered: yes, with one interpreter that Blossom brings, never one inside a plugin. The decision is [../decisions/javascript.md](../decisions/javascript.md), the architecture "Scripts" in [../architecture/plugins.md](../architecture/plugins.md), and the guide "Writing it in JavaScript" in [../plugins.md](../plugins.md).

- **Why not the kit of Extism.** Every relaxation of the table of A would hold for every module, also one picked from a file. With the engine in Blossom they hold for one file, by its hash: the table without a maximum, the nesting of 259 and `_initialize`. WASI is not linked: the twelve imports of the engine are answered by stubs of the host that tell the time of the call, give zeros for randomness and keep nothing written. The cost to compile, 40 MiB of 64, is within the rule as it is.
- **Why not Extism to run it.** A function of the host in Extism reaches only the memory of its kernel, and the engine needs one that reads strings in its own memory and calls back into it. So the host drives the C API the engine exports, `qjs_eval` and `qjs_call` among others, from Rust, on wasmtime, with the configuration and the constants of a module. That the engine exports such an API, with no runtime of JavaScript around it, was checked first.
- **Where it comes from.** The npm package `quickjs-wasi`, from Vercel Labs, MIT, with no dependency and no script run at installation; version 3.7.0, published on 2026-11-13, eighteen days before it was added, rather than 3.7.1, published the day before. Its `quickjs.wasm` is 638 148 bytes, SHA-256 `c0bd8f29…1363`.
- **Confirmed of what A measured,** on the version pinned: the imports are the same twelve, `_initialize` and the table without a maximum are there, the nesting is 259, and the cost to compile is within 64 MiB. It compiles in 0.6 s on a laptop with a load average of 3 to 12, against 4.9 s measured under a load of 20 to 60; once, for the life of Blossom.
- **Built.** The host runs scripts, `crates/infrastructure/src/plugin/script`; adds them from a file; `sdks/javascript`, with its types generated through `sdks/schema`, the reader of the schema the SDK in AssemblyScript now shares; `plugins/status` and `plugins/manifest` written again in `sdks/javascript/examples` and compared with their Rust in `sdks/parity`, which moved out of `sdks/assemblyscript` to hold both; the plugins in JavaScript that must fail the battery, in `sdks/javascript/fixtures`; and `bun run plugin <name> javascript`. The catalog publishes a plugin in JavaScript as `modules/<identifier>/<version>.js`, with the kind `script` in its entry, version 2 of the format. A catalog built from a commit with one plugin in JavaScript and one in AssemblyScript added under `plugins/`, then removed, published both, and each gave the same SHA-256 built from a second copy of the repository at another path.

## Out of scope

- Any change to the inspection or to the limits of a call.
- Publishing the SDK on npm.
