# Phase 44: Gajae-Code adapter

## Goal

Gajae-Code, the fork of Oh My Pi whose program is `gjc`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its first prompt as its name, its tool calls as steps, its terminal, and when its `ask` waits for an answer.

**State: built, from the documentation and the source.** The adapter is in `adapters/gjc`, connected with one click like the others, and was never run against a real Gajae-Code: nothing below is *tested*. It uses the mechanism of [../decisions/module.md](../decisions/module.md) and the piece of the SDK of [pi.md](pi.md), as it is. What a run must show is in "Not verified" and in the checks of [../../adapters/gjc/README.md](../../adapters/gjc/README.md#checks-by-hand).

## How it was researched

Gajae-Code was not installed or run, and nothing under `~/.gjc` was read. Its documentation and its source, open under MIT, were read at commit `5389a2dd3af9391b597198d0b7b775888cb4958b` of [Yeachan-Heo/gajae-code](https://github.com/Yeachan-Heo/gajae-code), 28 November 2026, the version 0.22.3 of `packages/coding-agent`: `docs/hooks.md`, `docs/gjc-plugins.md`, `docs/ooo-bridge-extension-contract.md` and `docs/environment-variables.md`; and in `packages/coding-agent/src`, `extensibility/extensions/types.ts`, `loader.ts` and `runner.ts`, `extensibility/shared-events.ts`, `discovery/builtin.ts` and `helpers.ts`, `modes/controllers/input-controller.ts`, `session/agent-session.ts`, `sdk/session.ts`, `main.ts`, the tools of `tools/` and `edit/`, and `packages/agent/src/agent-loop.ts` and `types.ts`, and `packages/utils/src/dirs.ts`. A statement marked *documented* is in those pages; *in the source* is read in the code at that commit; *supposed* is an inference.

## Two places a module can go

| Place | What loads there | Verdict |
|---|---|---|
| `~/.gjc/agent/hooks/pre/<tool>.ts` and `post/<tool>.ts` | A module per tool, imported with Bun, given the in-process `HookAPI`; `pre` runs as `tool_call`, awaited with no timeout, and fails closed: a throw blocks the tool (*documented*: `docs/hooks.md`, "Native GJC hook directories") | Not used: one file per tool, and the events are those the decision of the module never listens to |
| `~/.gjc/agent/extensions/<name>.ts` | One module, loaded at the start of a session, with the API of extensions of Oh My Pi: `pi.on(name, handler)`, the context with `cwd` and `sessionManager.getSessionId()` (*documented*: `docs/gjc-plugins.md`, "One local extension", and `docs/ooo-bridge-extension-contract.md`; *in the source*: `discovery/builtin.ts`, `loadExtensionModules`, and `extensions/loader.ts`, `discoverAndLoadExtensions`) | Chosen: one file of Blossom's own, as for Oh My Pi |

So the mechanism of the module is used as it is, with one file, and the piece of the SDK takes it without a change: the module maps the events of Gajae-Code to those `readExtensionEvent` knows.

## Extensions of Gajae-Code

### Where and how they load

- The user folder is `~/.gjc/agent/extensions`; the extensions of a project, `.gjc/extensions`, are skipped by the native provider (*in the source*: `discoverAndLoadExtensions` passes over `level === "project"`). `GJC_CONFIG_DIR`, `GJC_CODING_AGENT_DIR` and their older names `PI_CONFIG_DIR` and `PI_CODING_AGENT_DIR` move it (*documented*: `docs/environment-variables.md`); Blossom follows none of them. `extension-module:<name>` among the disabled extensions turns one off (*in the source*: `isDisabledName`).
- There is no step of trust for a module of the user folder (*documented*: `docs/hooks.md`, "those loaded modules have no separate workspace-trust prompt").
- It runs on Bun 1.4 or later (*in the source*: `engines` of `packages/coding-agent/package.json`). That `node:http` reaches a Unix socket there is *supposed*.
- The interactive `gjc` makes its session with `createAgentSession` in its own process (*in the source*: `main.ts`), so the process the module sends is supposed to be the one in the terminal.

### Handlers

- Handlers run in turn, each awaited, thirty seconds at most, and `session_shutdown` a bounded time (*in the source*: `runner.ts`, `EXTENSION_HANDLER_TIMEOUT_MS`). A throw or a block of `tool_call` stops the tool (*documented*). The module never listens to `tool_call` or `tool_result`, and every handler returns at once.
- **No change to the agent.** Gajae-Code checks for handlers of `tool_call`, `tool_result`, `before_agent_start`, the events of reasoning and of retries, and of the events before a switch, a compaction, a branch or a tree, before it changes how it works (*in the source*: `hasHandlers` in `wrapper.ts` and `agent-session.ts`). The module listens to none of them. It listens to `input`, whose handlers can transform or handle a prompt, and returns nothing, which changes nothing (*in the source*: `input-controller.ts`). Unlike Oh My Pi, Gajae-Code has no speculative launch that a listener turns off (*in the source*: no `hasLifecycleHandlers`).

### The events the module reports

| Event | Its fields read | Sent as | The adapter reports |
|---|---|---|---|
| `input` | `text`, `source` (*in the source*: `InputEvent`) | `input` | The session started if unknown; working; the title; the terminal |
| `agent_start` | none | `agent_start` | The session started if unknown; working |
| `tool_execution_start`, `tool_execution_end` | `toolCallId`, `toolName`, `args`, `isError` (*in the source*) | the same | A step; its end |
| `agent_end` | `stopReason`, `maintenanceOutcome` (*in the source*: `shared-events.ts`) | `agent_end`, continuing when `stopReason` is `maintenance` and the outcome `pruned`, `compacted` or `promoted` | Done when it does not continue |
| `agent_failed` | none read; it carries an error, never sent | `agent_end` | Done |
| `session_switch` | none (*in the source*: `reason` new, resume, fork) | `session_switch` | The other sessions of the process closed |
| `session_shutdown` | none | `session_shutdown` | Closed |

- **The end of a turn.** `agent_end` has no `willContinue` in Gajae-Code. Its `stopReason` is `completed`, `paused`, `cancelled` or `maintenance`; a maintenance whose outcome is `pruned`, `compacted` or `promoted` goes on by itself (*in the source*: `isContinuingMidRunMaintenanceOutcome` in `packages/agent/src/types.ts`), and `paused` ends the loop at a safe point. `agent_failed` is "fired when an agent run fails before emitting agent_end" (*in the source*: `AgentFailedEvent`).
- **Questions.** The tool `ask` waits for the user between its start and its end (*supposed*, as for Oh My Pi). Gajae-Code has no events of approvals, of plan reviews or of dialogs of extensions (*in the source*: not in `ExtensionEvent`), so nothing else makes a session need you.
- **Subagents.** A session of a subagent gets `ctx.sessionMetadata.kind` `sub` (*in the source*: `sdk/session.ts`). The module sends nothing from those.
- **The tools.** `read`, `write` and `edit` take `path`; `read` may add a range after a colon; `bash`, `find` for files, `search`, `ast_grep`, `ast_edit`, `ask`, `subagent`, `todo_write` and `web_search` (*in the source*: `tools/`, `edit/`). The step of `find` reads "Finding files", of `subagent` "Running a subagent", of `ask` "Asking a question".

## Decisions

- The module is `~/.gjc/agent/extensions/blossom.ts`, a copy of `adapters/gjc/extension.ts`; nothing goes in `~/.gjc/agent/hooks`.
- It reports the eight events above and answers nothing; `agent_failed` and `agent_end` reach the SDK as one event, mapped in the module.
- The sessions of subagents are not shown.
- The tile shows initials on `#f2f2f0`, with black: Simple Icons has no mark of Gajae-Code.

## Not verified

1. That Gajae-Code loads the module and that `node:http` reaches the socket from it.
2. That the interactive `gjc` runs its session in the process of the terminal.
3. That `session_switch` comes with the context of the new session.
4. That `tool_execution_start` of `read`, `edit` and `write` carries `path` in `args`.
5. That an `agent_end` of a maintenance that continues is followed by an `agent_start`, and none by a second end of the same turn.
