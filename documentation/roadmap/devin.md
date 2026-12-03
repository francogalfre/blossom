# Phase 34: Devin CLI adapter

## Goal

Devin CLI, the program `devin`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, the terminal it runs in, and its permission prompts answered with Allow and Reject from the notch.

**State: built, from the documentation.** The adapter is in `adapters/devin`, connected with one click like the others, and was never run against a real Devin CLI: nothing below is *tested*. It is the tracker of the SDK that reads the format of Claude Code, told the differences of Devin CLI by a dialect. What a run must show is in "Not verified" and in the checks of [../../adapters/devin/README.md](../../adapters/devin/README.md#checks-by-hand).

## How it was researched

Devin CLI was not installed or run, and nothing under `~/.config/devin` was read. Only its documentation was read, on 2 December 2026: [Hooks](https://docs.devin.ai/cli/extensibility/hooks/overview.md) and [Lifecycle Hooks](https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md). A statement marked *documented* is on those pages; one marked *supposed* is an inference.

## Devin CLI hooks

### The files

- A project has `.devin/hooks.v1.json`, whose whole content is the object of hooks, and the key `hooks` of `.devin/config.json` and `.devin/config.local.json`; the user has the key `hooks` of `~/.config/devin/config.json`; and Devin CLI also loads the hooks of `.claude/settings.json`, `.claude/settings.local.json`, `~/.claude.json`, `~/.claude/settings.json` and `~/.claude/settings.local.json` while `read_config_from.claude` is on, the default (*documented*). Blossom writes the file of the user, merged after the user's hooks; the files of a project are never touched.
- Each event holds groups with a `matcher`, a regular expression on `tool_name`, all tools when it is empty or missing, and a list `hooks` of `command` or `prompt`, with an optional `timeout` in seconds (*documented*). Blossom's groups have no `matcher`. A default timeout is not documented, so the hook of `PermissionRequest` names 65 seconds.
- `/hooks` lists the hooks loaded and their files (*documented*).

### How a command hook runs

- A shell command with the payload on standard input and `DEVIN_PROJECT_DIR`, "the project root directory", in its environment (*documented*). That the parent of the shell is the process of Devin CLI is *supposed*.
- Exit 0 continues, exit 2 blocks, any other status is logged and does not block (*documented*). JSON on standard output may set `decision`, `approve` or `block`, with `reason`, and `hookSpecificOutput` (*documented*).

### The payload

Every payload carries `hook_event_name`, `session_id` and `prompt_id`, absent before the first prompt (*documented*). It shows no `transcript_path` and no `cwd`.

| Event | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `UserPromptSubmit` | `prompt` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_name`, `tool_input` | The tool in use; a step. `ask_user_question` and `exit_plan_mode` need you |
| `PermissionRequest` | `tool_name`, `tool_input` | A request in the panel |
| `PostToolUse` | `tool_name`, `tool_input`, `tool_response` with `success`, `output` and `error` | The step completed, or failed when `success` is `false` |
| `Stop` | `stop_hook_active` | Done |
| `SessionEnd` | `reason`; not fired in the cloud | Closed |
| `SessionStart`, `PostCompaction` | `source`; `summary` | Not installed |

The tools: `read`, `write`, `edit`, `apply_patch`, `notebook_read`, `notebook_edit`, `grep`, `glob`, `exec`, `get_output`, `write_to_process`, `kill_shell`, `webfetch`, `ask_user_question`, `todo_write`, `exit_plan_mode`, `skill`, `run_subagent`, `read_subagent`, `request_scope`, the tools of managing MCP, and `mcp__<server>__<tool>` (*documented*). Only `exec` shows its input, `command` and `shell_id` (*documented*), so only a command carries what it would do in a request.

### What the SDK learned

The piece of the SDK that reads the format of Claude Code takes a `HookDialect`: whether a payload needs `transcript_path`, whether a `PostToolUse` whose `tool_response.success` is `false` is a failure, and the shape of the answer of a permission. The dialect of Claude Code is the default, so the adapters of Claude Code, Qoder CLI and Qwen Code are unchanged and their templates stay byte for byte. A template that names a variable of the folder sends it in the header `Blossom-Folder`, kept in the shell only as an absolute path of 1024 characters at most of letters, digits, spaces and `. _ / @ , + = : % -`; `listenForHooks` checks it again and passes it to `read`, which takes it only when the payload has no `cwd`. Devin CLI sends `DEVIN_PROJECT_DIR` there.

### Permissions

The example of `PermissionRequest` prints `{"decision": "approve"}`; `block` denies an action (*documented*). Allow answers `approve`, Reject `block` with the reason "Rejected in Blossom.". The adapter holds the hook sixty seconds with the rules of the Claude Code adapter. Devin CLI suggests no rule, so Always is never offered. How Devin CLI asks in its terminal while the hook waits is *supposed* to come after the hook.

### The hooks of Claude Code

Devin CLI runs the hooks Blossom installs for Claude Code. Their guard ends at `DEVIN_PROJECT_DIR` before they post, and the Claude Code adapter drops a payload without `transcript_path`; see [adapter.md](adapter.md#other-agents-that-run-these-hooks). So a session of Devin CLI posts only to its own adapter and is counted once; a test of the adapter runs both sets of hooks with that variable set.

## Decisions

- The hooks go into `~/.config/devin/config.json`, merged after the user's, never into the files of a project.
- Allow and Reject answer a permission from the notch, held sixty seconds; questions and plans are shown as a session that needs you.
- The folder comes from `DEVIN_PROJECT_DIR`, sent by the hooks in a header.
- The tile shows initials on `#f2f2f0` with black: Simple Icons 16.39.0 has no mark of Devin.

## Not verified

1. That the parent of the shell of a hook is the process of Devin CLI for the whole session.
2. That `block` from the hook of `PermissionRequest` denies the call, and what the terminal shows meanwhile.
3. That the payload carries no `cwd`.
4. That `DEVIN_PROJECT_DIR` is set for the hooks of the user.
5. That `success` is `false` for a call that failed.
6. That Devin Desktop reads `~/.config/devin/config.json` and its sessions show as sessions of Devin CLI.
