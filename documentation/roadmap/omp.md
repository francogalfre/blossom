# Phase 43: Oh My Pi adapter

## Goal

Oh My Pi, the fork of Pi whose program is `omp`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its first prompt as its name, its tool calls as steps, its terminal, and when it waits for an approval, an answer or the review of a plan. Its plan reviews are answered from the notch.

**State: built, from the documentation and the source.** The adapter is in `adapters/omp`, connected with one click like the others, and was never run against a real Oh My Pi: nothing below is *tested*. It uses the mechanism of [../decisions/module.md](../decisions/module.md) and the piece of the SDK of [pi.md](pi.md). What a run must show is in "Not verified" and in the checks of [../../adapters/omp/README.md](../../adapters/omp/README.md#checks-by-hand).

## How it was researched

Oh My Pi was not installed or run, and nothing under `~/.omp` was read. Its documentation and its source, open under MIT, were read at commit `b28e2104d02b69fca858746c2e1284beba543099` of [can1357/oh-my-pi](https://github.com/can1357/oh-my-pi), 3 December 2026, after its release 19.4.1: `README.md`, `docs/extensions.md`, `docs/extension-loading.md`, `docs/approval-mode.md`, `docs/environment-variables.md` and `docs/tools/task.md`; and in `packages/coding-agent/src`, `extensibility/extensions/types.ts`, `runner.ts`, `loader.ts` and `wrapper.ts`, `extensibility/shared-events.ts`, `extensibility/plugins/legacy-pi-compat.ts`, `discovery/helpers.ts`, `modes/interactive-mode.ts`, `modes/warp-events.ts`, `modes/acp/acp-agent.ts`, `session/session-tools.ts` and `tools/registry.ts`. A statement marked *documented* is in those pages; *in the source* is read in the code at that commit; *supposed* is an inference.

## Extensions of Oh My Pi

### Where and how they load

- Oh My Pi loads the `.ts` and `.js` files of `~/.omp/agent/extensions`, of `.omp/extensions` in the folder it starts in, of its settings and of `-e`, with no step of trust (*documented*: `docs/extension-loading.md`). `PI_CONFIG_DIR`, `PI_CODING_AGENT_DIR` and `--profile` move the folder (*documented*); Blossom follows none of them. `/extensions` and `disabledExtensions` turn one off (*documented*).
- It runs on Bun only, as a binary or a package (*documented*: `README.md`), and imports an extension with the transpiler of Bun; `node:` imports pass through (*in the source*: `legacy-pi-compat.ts`). That `node:http` reaches a Unix socket there is *supposed*.
- The factory is bound again for each session of a subagent, with `ctx.agent.kind` `sub` (*documented*). The module sends nothing from those.

### Handlers

- Handlers run in turn, each awaited, thirty seconds at most, and `session_shutdown` two seconds (*in the source*: `runner.ts`). A throw or a timeout of `tool_call` blocks the call (*in the source*). The module never listens to `tool_call` or `tool_result`, and every handler returns at once.
- A throw in a timer or a promise left alone ends the session (*documented*). Everything of the module runs inside `try`.
- **A cost.** The speculative launch of the subagents of `task` needs "no extension `tool_call`/`tool_result`/approval lifecycle handlers" (*documented*: `docs/tools/task.md`). The module listens to approvals, so those subagents start when the call ends.

### The events the module reports

| Event | Its fields read | The adapter reports |
|---|---|---|
| `input` | `text`, `source`; not sent in ACP or print (*documented*) | The session started if unknown; working; the title; the terminal |
| `agent_start` | none | The session started if unknown; working |
| `tool_execution_start`, `tool_execution_end` | `toolCallId`, `toolName`, `args`, `isError`; the end carries no `args` (*in the source*) | A step; its end |
| `agent_end` | `willContinue`, true when Oh My Pi goes on by itself (*in the source*) | Done when it does not |
| `tool_approval_requested`, `tool_approval_resolved` | `toolCallId`, `toolName`; emitted only while an extension listens and a call waits for approval (*documented*) | Needs you between the two |
| `plan_review_requested` | `reviewId`, `planContent`, `options` (*documented*) | A request with the plan, answered from the notch |
| `plan_review_resolved` | `reviewId`, `by` (*documented*) | The request withdrawn, working |
| `session_switch` | `reason` (*documented*) | The other sessions of the process closed |
| `session_shutdown` | none, when the process ends (*in the source*) | Closed |

- **Questions.** The tool `ask` waits for the user between its `tool_execution_start` and its end, as the bridge of Oh My Pi for Warp reads it (*in the source*: `modes/warp-events.ts`); there are no `ui_prompt_start` and `ui_prompt_end` in Oh My Pi (*in the source*: not in `ExtensionEvent`).
- **Approvals.** The default mode, `yolo`, asks none; `always-ask`, `write`, rules of `tools.approval` and the checks of commands do (*documented*: `docs/approval-mode.md`). No extension can answer one (*documented*: "observability").
- **The tools.** `read` and `write` take `path`; `edit` takes `input` in its default mode, with no `path`; `bash` takes `command`; `find` searches the code; `ask` asks; `task` runs subagents (*in the source*: `tools/registry.ts`, `docs/tools`). There is no `ls`.

### The plan review

`ctx.resolvePlanReview(reviewId, choice, input?)` answers the open review: `execute`, `compact` and `keep` approve, `refine` sends `input.feedback` back as the next prompt of planning and needs it not empty, and `save` keeps the review open; the first answer, of the terminal or of an extension, wins, and the picker stays open meanwhile (*documented*). `execute` is "Approve and execute", which starts from the plan alone (*in the source*: `interactive-mode.ts`). `plan_review_resolved` fires after every handler of `plan_review_requested` returned, so a handler must not await the answer (*documented*).

The module posts the review in its turn and does not wait for it in the handler. The adapter raises a permission request whose content is the plan, with Approve and Keep planning, which takes a note, as for `ExitPlanMode` of Claude Code. Approve answers `execute`; Keep planning answers `refine` with the note, or "Keep planning: the plan was not approved in Blossom." without one; the module checks the answer and calls `resolvePlanReview`. An answer in Oh My Pi fires `plan_review_resolved`, on which the module drops its post, which withdraws the request. Reviews exist only in the interactive terminal (*in the source*).

## Decisions

- The module is `~/.omp/agent/extensions/blossom.ts`, a copy of `adapters/omp/extension.ts`.
- It reports the eleven events above; it answers only a plan review, with `execute` or `refine`.
- Approve is `execute`, the first choice of Oh My Pi; `keep`, `compact` and `save` are made in Oh My Pi. The adapter holds a review fifteen minutes, the module sixteen.
- A turn ends at `agent_end` without `willContinue`; `session_switch` closes the other sessions of the process; the sessions of subagents are not shown.
- The tile shows initials on `#f2f2f0`, with black: Simple Icons 16.39.0 has no mark of Oh My Pi.

## Not verified

1. That Oh My Pi loads the module and that `node:http` reaches the socket from its binary.
2. That `resolvePlanReview` of the context of a handler that already returned answers the review.
3. That `session_switch` comes with the context of the new session.
4. That `tool_execution_start` of `read` and `write` carries `path` in `args`.
5. That a session of `omp acp` reports through `agent_start`, and that the processes it sends lead to no terminal there.
