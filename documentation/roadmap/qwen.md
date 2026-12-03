# Phase 31: Qwen Code adapter

## Goal

Qwen Code, the program `qwen`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, how many subagents run, the terminal it runs in, and its permission prompts answered with Allow and Reject from the notch, with the command, the edit or the file they would run or write.

**State: built, from the documentation and the source.** The adapter is in `adapters/qwen`, connected with one click like the others, and was never run against a real Qwen Code: nothing below is *tested*. Its hooks are read by the piece of the SDK that reads the format of Claude Code, `sdks/adapter/source/format`, with the names of the tools of Qwen Code. What a run must show is in "Not verified" and in the checks of [../../adapters/qwen/README.md](../../adapters/qwen/README.md#checks-by-hand).

## How it was researched

Qwen Code was not installed or run, and nothing under `~/.qwen` was read. Qwen Code is open source under Apache-2.0, [QwenLM/qwen-code](https://github.com/QwenLM/qwen-code). Everything below was read at commit `8bdcf17876997d0c55a42d23ff50c7f1e534faae` of 2 December 2026, version 0.29.2:

- the page [Hooks](https://qwenlm.github.io/qwen-code-docs/en/users/features/hooks/), built from `docs/users/features/hooks.md` of that commit, and [Settings](https://qwenlm.github.io/qwen-code-docs/en/users/configuration/settings/), marked *documented*;
- the code, marked *source* with the file: `packages/core/src/hooks` (`types.ts`, `hookRunner.ts`, `hookPlanner.ts`, `hookRegistry.ts`, `hook-timeout.ts`, `hookEventHandler.ts`), `packages/core/src/core/toolHookTriggers.ts`, `packages/core/src/core/coreToolScheduler.ts`, `packages/core/src/confirmation-bus/message-bus.ts`, `packages/core/src/tools`, `packages/core/src/utils/envVarResolver.ts`, `packages/cli/src/config/settingsSchema.ts` and `hook-approvals.ts`.

A statement marked *supposed* is an inference from the others.

## Qwen Code hooks

### The file

- Hooks are the object `hooks` of `~/.qwen/settings.json`, the settings of the user, and of `.qwen/settings.json` of a project, loaded each from its own source (*documented*; *source*: `hookRegistry.ts`). Blossom merges its hooks into the file of the user after theirs, with the code that does it for Claude Code; the file of a project is never touched.
- The shape is that of Claude Code: each event holds groups with an optional `matcher`, all tools when it is missing, and a list `hooks` of handlers, `command`, `http` or `prompt` (*documented*; *source*: `hookPlanner.ts`). Blossom's groups have no `matcher`.
- The hooks of a project run only once the user approves them, in `~/.qwen/hookApprovals.json`; "user hooks load regardless of folder trust" (*documented*; *source*: `hook-approvals.ts`). Hooks are on by default.
- `"disableAllHooks": true` at the root turns every hook off (*documented*; *source*: `settingsSchema.ts`). Blossom then leaves the file alone and the row says that its configuration turns its hooks off; it never changes the key. `--bare`, `--safe-mode` and a sandbox of the shell turn them off too, for that run (*source*).
- Every `$NAME` and `${NAME}` of a command is replaced by the value Qwen Code has when it loads the hooks, and a name it does not have is left as it is (*documented*; *source*: `envVarResolver.ts`). `${NAME-}` names no variable it has, so it is left for the shell; `$HOME` gives the same value either way.
- `QWEN_HOME` is *supposed* to move the folder, as it moves where sessions are kept (*source*); Blossom writes the default one.

### How a command hook runs

- With `bash -c <command>` from the `PATH`, the payload on standard input, in a process group of its own, with the environment of Qwen Code and `QWEN_PROJECT_DIR`, `CLAUDE_PROJECT_DIR`, `GEMINI_PROJECT_DIR` and variables `QWEN_CODE_*` (*documented* for the first three; *source*: `hookRunner.ts`). Its parent is the process of Qwen Code, except for `MessageDisplay`, `StopFailure` and `SessionDelete`, which run under a process of Qwen Code that outlives it (*source*). So the hook of `StopFailure` names no process.
- A `timeout` of 1000 or more is read as milliseconds, a smaller one as seconds; 60 seconds by default (*documented*; *source*: `hook-timeout.ts`).
- Exit 0 and JSON on standard output decide; exit 2 blocks; plain text becomes context for `UserPromptSubmit` and `SessionStart` (*documented*). Every hook of Blossom sends what `curl` receives to `/dev/null`, but that of `PermissionRequest`.

### The payload

Every payload holds `session_id`, `transcript_path`, empty when the chat is not recorded, `cwd`, `hook_event_name`, `timestamp` and `permission_mode`, and `agent_id` inside a subagent (*documented*; *source*: `types.ts`).

| Event | Its fields (*source*: `types.ts`) | The adapter reports |
|---|---|---|
| `UserPromptSubmit` | `prompt` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_name`, `tool_input`, `tool_use_id` | The tool in use; a step. `ask_user_question` and `exit_plan_mode` need you |
| `PermissionRequest` | `tool_name`, `tool_input`, no `tool_use_id`, and no `permission_suggestions` in practice | A request in the panel |
| `PostToolUse`, `PostToolUseFailure` | the fields of `PreToolUse`, with `tool_response`, or `error` | The step completed or failed; a request for that call leaves the panel |
| `PostToolBatch` | | Every call left running fails; requests of the batch leave the panel |
| `Notification` | `notification_type`: `permission_prompt`, `idle_prompt`, `auth_success` | Needs you on `permission_prompt`; done on `idle_prompt` |
| `SubagentStart`, `SubagentStop` | `agent_id`, `agent_type` | One more subagent, one fewer |
| `Stop` | `stop_hook_active`, `last_assistant_message`, `background_tasks` | Done |
| `StopFailure` | `error` | Failed |
| `SessionEnd` | `reason` | Closed |
| The other events of the 23 | | Not installed |

`tool_name` is the identifier of the tool in Qwen Code, such as `write_file`; the names of Claude Code are taken only in a `matcher` (*documented*; *source*: `canonicalToolName`). The adapter reads `run_shell_command` with `command`, `description` and `is_background`; `edit` with `file_path`, `old_string` and `new_string`; `write_file` with `file_path` and `content`; `read_file` with `file_path`; `agent` with `description`; `notebook_edit` with `notebook_path` (*source*: `packages/core/src/tools`). A server tool is `mcp__<server>__<tool>`.

### Permissions

`PermissionRequest` runs only when Qwen Code would show its confirmation: not in YOLO mode, not for a call a rule or the mode allows, not in `qwen -p`, which denies first (*source*: `coreToolScheduler.ts`). It answers with `hookSpecificOutput.decision.behavior`, `allow` or `deny` with a `message` (*documented*). A hook that prints nothing, or fails, leaves the confirmation. Qwen Code waits sixty seconds at most for the answer of a `PermissionRequest`, whatever the timeout of the hook (*source*: the default of `MessageBus.request`), so the hook waits fifty seconds and names a timeout of 55. `interrupt` is read and has no effect (*source*). Qwen Code sends no suggestion, so Always is not offered.

### The hooks of Claude Code

Qwen Code reads `~/.claude/settings.json` only to import MCP servers (*source*: `claudeMcpImport.ts`), never its hooks, so the hooks Blossom puts there for Claude Code do not run in Qwen Code, and their guard is not extended. If it ever loads them, `QWEN_PROJECT_DIR`, which it sets for every hook, is the variable to test there; `CLAUDE_PROJECT_DIR`, which it sets too, is not.

## Decisions

- The hooks go into `~/.qwen/settings.json`, merged after the user's, never into the file of a project. A file that turns hooks off is left alone, and the row says so.
- The hook of `PermissionRequest` waits fifty seconds, ten below the wait of Qwen Code, and names a timeout below 1000.
- The adapter is the tracker of the SDK with the names of the tools of Qwen Code; questions and plans are shown as a session that needs you.
- The tile shows the mark `qwen` of the catalog on `#6950ef`, the color Simple Icons gives it, with white, which contrasts more.

## Not verified

1. That the parent of `bash` is the process of Qwen Code for the whole session.
2. That the `tool_input` of `PostToolUse` equals that of `PermissionRequest`; `PreToolUse` gets a copy with its paths unescaped, so a request answered in the terminal may stay in the panel until the batch ends.
3. That `background_tasks` of `Stop` lists a subagent still running in the shape of Claude Code.
4. That the hook of a prompt finds the terminal through the process of Qwen Code.
