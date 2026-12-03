# Phase 42: Pi adapter

## Goal

Pi, the coding agent of Earendil and its program `pi`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its first prompt as its name, its tool calls as steps, its terminal, and when a dialog of one of its extensions waits for the user.

**State: built, from the documentation and the source, observing.** The adapter is in `adapters/pi`, connected with one click like the others, and was never run against a real Pi: nothing below is *tested*. Pi has no hooks of the shell, so it is the first agent connected by a module of Blossom's own that it loads into its process; the mechanism is decided in [../decisions/module.md](../decisions/module.md). What a run must show is in "Not verified" and in the checks of [../../adapters/pi/README.md](../../adapters/pi/README.md#checks-by-hand).

## How it was researched

Pi was not installed or run, and nothing under `~/.pi` was read. Its documentation and its source, open under MIT, were read at commit `4fcd17e92adaf1595e206768dbbd2904b1147595` of [earendil-works/pi](https://github.com/earendil-works/pi), its release 1.7.0 of 27 November 2026, to which `badlogic/pi-mono` redirects: in `packages/coding-agent`, `docs/extensions.md`, served as [Extensions](https://docs.pi.dev/latest/extensions), `docs/security.md`, `docs/environment-variables.md`, `docs/cli.md` and `docs/quickstart.md`; `src/core/extensions/types.ts`, `loader.ts`, `runner.ts`, `jiti-loader.ts`, `jiti-static-loader.ts` and `virtual-modules.ts`; `src/config.ts`, `src/core/agent-session.ts`, `src/core/session-manager.ts`, `src/core/resource-loader.ts` and the tools of `src/core/tools`; and `packages/agent/src/agent.ts` and `agent-loop.ts`. A statement marked *documented* is in those pages; *in the source* is read in the code at that commit; *supposed* is an inference.

## Extensions of Pi

### Where and how they load

- Pi loads every `.ts` and `.js` file of `~/.pi/agent/extensions`, the global folder, then the folder of a project, `.pi/extensions`, once the project is trusted, and the paths of `-e` (*documented*; *in the source*: `discoverAndLoadExtensions`). A global extension needs no trust. `PI_CODING_AGENT_DIR` moves the folder (*in the source*: `getAgentDir`); Blossom does not follow it.
- A file is loaded with `jiti`, as TypeScript without compiling, and its default export is a function that receives the API, `pi.on(name, handler)` among it (*in the source*: `loadExtensionModule`). Pi runs on Node 22.19 or later, from its installer or npm, or as a binary built with Bun, from its releases (*in the source*: `package.json`, `scripts/build-binaries.sh`). The built-ins of Node can be imported (*documented*); that `node:http` reaches a Unix socket from both is *supposed*.
- Extensions load when a session starts, and again after `/reload`, `/new`, `/resume`, `/fork` and `/clone` (*documented*).

### Handlers

- `runner.emit` awaits every handler in turn, and the loop of the agent awaits the emit, so a handler that returns a promise holds the agent (*in the source*). Every handler of the module returns at once with nothing.
- An error of a handler is caught and reported, except in `tool_call`, where it blocks the tool (*documented*). The module never listens to `tool_call` or `tool_result`.
- `ui_prompt_start` and `ui_prompt_end` are dispatched without being awaited (*documented*; *in the source*: `emitUIPromptEvent`).
- A context kept from a runtime that was replaced throws when it is read (*in the source*: `assertActive`). The module reads it inside `try`.

### The events the module reports

| Event | Its fields read | The module sends | The adapter reports |
|---|---|---|---|
| `input` | `text`, `source` (*in the source*) | The first 4096 characters of `text`, the variables of the terminal and the processes of Pi and its parent | The session started if unknown; working; the title from the first prompt; the terminal |
| `agent_start` | none | nothing more | The session started if unknown; working |
| `tool_execution_start` | `toolCallId`, `toolName`, `args` (*in the source*) | The call, the tool and `path` of `args` when it is a text | A step |
| `tool_execution_end` | `toolCallId`, `toolName`, `isError` (*in the source*) | The call, the tool and whether it failed | The step completed or failed |
| `ui_prompt_start`, `ui_prompt_end` | none | nothing more | Needs you between the two |
| `agent_settled` | `aborted` | nothing more | Done |
| `session_shutdown` | `reason`: `quit`, `reload`, `new`, `resume`, `fork` (*documented*) | The reason | Closed, unless `reload` |

Every post carries the identifier of the session, `ctx.sessionManager.getSessionId()`, and its folder, `ctx.cwd` (*in the source*), and the process of Pi in `Blossom-Process`.

- **`agent_settled`, not `agent_end`.** `agent_end` comes at the end of a low-level run, after which Pi may retry, compact or take queued messages; `agent_settled` comes once it will not continue by itself (*documented*). It is in 1.7.0; an earlier Pi never ends a turn in the notch.
- **The dialogs.** `ui_prompt_start` and `ui_prompt_end` fire around `ctx.ui.select`, `confirm`, `input`, `editor` and `custom`, the blocking dialogs of extensions, nested ones merged into one span (*documented*). Pi itself asks no permission (*documented*: `docs/security.md`), and its own screens, the trust of a project among them, fire none (*in the source*). So the session needs you only while an extension asks you.
- **The tools.** `read`, `bash`, `edit` and `write` are on by default, `grep`, `find`, `ls` and `powershell` can be turned on; `read`, `edit` and `write` take `path`, and `bash` takes `command` and no description (*in the source*: `src/core/tools`). A step of `read`, `edit` and `write` names the file, `bash` and `powershell` say "Running a command", `find` "Finding files", the others a label.

### The terminal

The module runs in the process of Pi, which holds the terminal: with each prompt it sends `TERM_PROGRAM` and the other variables of [../decisions/place.md](../decisions/place.md) from `process.env`, and the processes of Pi and of its parent. The adapter reads the terminal device of Pi with `/bin/ps -o tty=`. In print, JSON and RPC modes Pi may have no terminal; the device is then not found and only the variables remain.

## Decisions

- The module is `~/.pi/agent/extensions/blossom.ts`, a copy of `adapters/pi/extension.ts`, Blossom's by the socket it names, see [../decisions/connecting.md](../decisions/connecting.md#modules).
- It reports the eight events above, a few fields of each, through a queue posted one at a time, one second at most each, one connection each; it imports `node:http` alone.
- Nothing is answered from the notch: Pi has no permission, and a dialog of an extension is the extension's.
- A session starts with its first `input` or `agent_start`, ends a turn at `agent_settled`, and closes at a `session_shutdown` that is not a reload, or when its process is gone.
- The tile shows the mark `pi` of Simple Icons 16.39.0 on `#f2f2f0`, with black.

## Not verified

1. That Pi loads the module, from the binary built with Bun and from npm, and that `node:http` reaches the socket from both.
2. That `tool_execution_start` carries `args` with `path` for `read`, `edit` and `write`, and `tool_execution_end` carries `isError`.
3. That `ctx.cwd` and the identifier of the session answer in every handler, the one of `session_shutdown` included.
4. That `agent_settled` comes once per prompt, after a retry or a compaction.
5. That a post in the background adds no wait a person notices to a turn.
