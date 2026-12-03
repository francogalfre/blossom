# Phase 46: MiMoCode adapter

## Goal

MiMoCode, the coding agent of Xiaomi whose program is `mimo`, a fork of OpenCode, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its first prompt as its name, its tool calls as steps, its terminal, and when it waits for a permission or an answer.

**State: built, from the source.** The adapter is in `adapters/mimo`, connected with one click like the others, and was never run against a real MiMoCode: nothing below is *tested*. It uses the mechanism of [../decisions/module.md](../decisions/module.md), with a plugin of MiMoCode for the module, and the piece of the SDK of [pi.md](pi.md) as it is. What a run must show is in "Not verified" and in the checks of [../../adapters/mimo/README.md](../../adapters/mimo/README.md#checks-by-hand).

## How it was researched

MiMoCode was not installed or run, and nothing under `~/.config/mimocode` or `~/.local/state/mimocode` was read. Its source was read at commit `a2ad358ac6612a567240e143124b32978f31ebd6` of [XiaomiMiMo/MiMo-Code](https://github.com/XiaomiMiMo/MiMo-Code), 30 November 2026, one squashed commit, its version 0.1.18: `README.md`, `LICENSE`, `USE_RESTRICTIONS.md`; `packages/plugin/src/index.ts`; and in `packages/cli/src`, `plugin/index.ts`, `shared.ts` and `loader.ts`, `config/plugin.ts`, `paths.ts` and `config.ts`, `bus/index.ts`, `session/status.ts`, `session.ts`, `message-v2.ts` and `prompt.ts`, `permission/index.ts`, `question/index.ts`, `server/server.ts`, `cli/cmd/tui/thread.ts` and `worker.ts`, `flag/flag.ts`, the tools of `tool/`, and `packages/shared/src/global.ts`. A statement marked *in the source* is read in the code at that commit; *supposed* is an inference.

## The license

The code is under MIT, "Copyright (c) 2026 MiMo Code, Xiaomi Corporation" and "Copyright (c) 2025 opencode" (*in the source*: `LICENSE`). `USE_RESTRICTIONS.md` adds uses the user agrees not to make of MiMoCode or its derivatives: unlawful or malicious ones, infringing the rights of others, harming people, military ones, malicious cyber activity, processing personal data without authorization or automating platforms against their terms, and running high-risk actions autonomously without human oversight. Blossom copies no code of MiMoCode, and its plugin is code of Blossom's that MiMoCode loads; none of the restrictions bears on showing the sessions of the user to the user. The last one would bear on a Blossom that answered permissions by itself; it answers none.

## Which OpenCode it forked

OpenCode 1, not OpenCode 2 (*in the source*): its server has `GET /event`, `GET /global/event` and `POST /permission/:requestID/reply`, its bus `session.status`, `session.idle`, `message.part.updated` and `permission.asked`, and it has none of `/api/event`, `service.json` or `session.execution.*`, which the adapter of OpenCode 2 reads, see [opencode.md](opencode.md).

## Two ways in

| Way | What the source says | Verdict |
|---|---|---|
| A client of its server, as the adapter of OpenCode is of the service of OpenCode 2 | The terminal binds a listener on `127.0.0.1` at a random port even when it talks to its worker in process, and publishes `{pid, hostname, port, url, started}` in `$XDG_STATE_HOME/mimocode/llm-server/<hash>/server-<pid>-<port>.json` (*in the source*: `thread.ts`, `server.ts`, `llm-server/tokens.ts`). Every route but the `/v1` of models asks for basic authentication with a password drawn at random, kept in memory and "deliberately NOT written to `process.env`" (*in the source*: `flag.ts`, `generateServerPassword`, `server/middleware.ts`) | Not viable for a `mimo` started as usual: nothing outside its process knows the password. It would be with `MIMOCODE_SERVER_PASSWORD` exported before `mimo`, or with `mimo serve` and `mimo attach`, which change how the user starts it. There is no service shared between clients |
| A plugin in its global folder of plugins | `{plugin,plugins}/*.{ts,js}` of every folder of configuration is loaded, the global one `~/.config/mimocode` among them, with no step of trust, into the process of MiMoCode, with Bun (*in the source*: `config/plugin.ts`, `paths.ts`, `plugin/index.ts`) | Chosen: one file of Blossom's own, the mechanism of the module |

So the adapter shares nothing with `adapters/opencode`, which does not change, and the cross with its branch of acting is none. The way of the server, which would let Blossom answer permissions without installing anything, is left until MiMoCode publishes a way to reach it, see "What would answer permissions".

## Plugins of MiMoCode

### Where and how they load

- MiMoCode reads its configuration from `~/.config/mimocode`, or from `$MIMOCODE_HOME/config`, and also from `.mimocode` of the project and of the home folder, and from `MIMOCODE_CONFIG_DIR` (*in the source*: `shared/src/global.ts`, `config/paths.ts`). Blossom writes `~/.config/mimocode/plugins/blossom.ts` and follows none of the variables. `MIMOCODE_PURE` skips every plugin (*in the source*).
- A file whose default export is a function is a plugin of the old shape: MiMoCode calls it with its input and keeps the hooks it returns; every export of such a file must be a function (*in the source*: `getLegacyPlugins`, `applyPlugin`). The input carries `directory`, the folder of the instance, and a client of the server; the plugin uses only `directory`.
- Plugins load when the instance of a folder starts (*in the source*: `project/bootstrap.ts`).

### Its hooks

- `event` is called for every event of the bus, `void hook.event(...)` inside a synchronous loop, never awaited; a hook that throws there would throw inside the loop that feeds every plugin (*in the source*: `plugin/index.ts`, `bus.subscribeAll`).
- `chat.message` is called with the message of the user and its parts when the message is created, and awaited; a throw fails the prompt (*in the source*: `session/prompt.ts`, `plugin.trigger`, `Effect.promise`).
- `tool.execute.before` can change the arguments of a call or cancel it, and others change the requests to the model; `permission.ask` is declared in the types and called nowhere (*in the source*). The plugin returns none of them.

### The events the plugin reports

| Bus event | Its fields read | Sent as | The adapter reports |
|---|---|---|---|
| `chat.message` hook | `sessionID`; the first part of type `text` that is not `synthetic` | `input` | The session started if unknown; working; the title; the terminal |
| `session.status` | `sessionID`, `status.type` `busy` or `idle`; `retry` and `notice` read as nothing | `agent_start`, `agent_end` | Working; done |
| `message.part.updated` | `part.type` `tool`, `callID`, `tool`, `sessionID`, `state.status`, `state.input.file_path` | `tool_execution_start` on the first `running` of a call, `tool_execution_end` on `completed` or `error` | A step; its end |
| `permission.asked`, `permission.replied` | `id`, `sessionID`, `permission`; `requestID` | `tool_approval_requested`, `tool_approval_resolved` | Needs you between the two |
| `question.asked`, `question.replied`, `question.rejected` | `id`, `sessionID`; `requestID` | `tool_approval_requested`, `tool_approval_resolved` | Needs you between the two |
| `session.created` | `info.id`, `info.parentID` | nothing | The session is a subagent's when it has a parent |
| `session.deleted` | `sessionID` | `session_shutdown` | Closed |

(*in the source*: `session/status.ts`, `message-v2.ts`, `session.ts`, `permission/index.ts`, `question/index.ts`; the bus hands a plugin `{type, properties}`, `bus/index.ts`.) The plugin keeps two sets in memory, 256 entries each: the calls it saw running, so a call that updates its part while it runs is one step, and the parent of each subagent, so the events of a subagent are dropped and its permissions and questions go to the session the user started.

- **The tools.** `read`, `write` and `edit` take `file_path`, and so does `multiedit`; `bash`, `glob`, `grep`, `apply_patch`, `task`, `webfetch` and `question` keep their names (*in the source*: `tool/`). The question tool is off unless `MIMOCODE_ENABLE_QUESTION_TOOL` is set (*in the source*: `flag.ts`).
- **What it never sends.** The patterns and the metadata of a permission, which hold the command and the diff; the input of a tool but its `file_path`; the output, the title and the metadata of a tool; the text of the model; the title MiMoCode writes for a session.

## Decisions

- The plugin is `~/.config/mimocode/plugins/blossom.ts`, a copy of `adapters/mimo/plugin.ts`, named `plugin.ts` in the package.
- It returns `event` and `chat.message` alone, both returning at once with nothing, inside `try`; it never uses the client it is given.
- No permission or question is answered from the notch: they make the session need you.
- The sessions of subagents are not shown.
- The tile shows initials on `#f2f2f0`, with black: Simple Icons has no mark of MiMoCode.

## What would answer permissions

The adapter of OpenCode answers permissions as one more client of a service, without code in OpenCode. For MiMoCode that needs its server reachable from outside its process: a documented registration that carries what a client needs, as `service.json` does for OpenCode 2. With it, the client of `adapters/opencode` would be a starting point, but the routes and events of OpenCode 1 differ from those of 2, so it would be a second client, not a parameter. A plugin could also answer through the client it is given, with the credential of MiMoCode; that is a step beyond what [../decisions/module.md](../decisions/module.md) lets a module do, and is not taken.

## Not verified

1. That MiMoCode loads the plugin from its global folder and that `node:http` reaches the socket from it.
2. That the interactive `mimo` runs its plugins in the process of the terminal, so the process sent is that one.
3. That every update of a tool part reaches `event`, `running` before `completed` or `error`.
4. That a subagent's session is created with `parentID` before it reports anything.
5. That `session.status` idle follows every busy, an interrupted turn's included.
