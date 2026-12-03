# Phase 36: Droid adapter

## Goal

Droid, the agent of Factory and its program `droid`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, the terminal it runs in, and when it waits for a permission or for input.

**State: built, from the documentation, observing.** The adapter is in `adapters/droid`, connected with one click like the others, and was never run against a real Droid: nothing below is *tested*. It is the tracker of the SDK that reads the format of Claude Code, with the names of the tools of Droid. Its permissions are answered in Droid. What a run must show is in "Not verified" and in the checks of [../../adapters/droid/README.md](../../adapters/droid/README.md#checks-by-hand).

## How it was researched

Droid was not installed or run, and nothing under `~/.factory` was read. Only its documentation was read, on 2 December 2026: [Hooks](https://docs.factory.com/harness/hooks). A statement marked *documented* is on that page; one marked *supposed* is an inference.

## Droid hooks

### The file

- A settings folder holds `settings.local.json`, under its key `hooks`, `hooks.json`, keyed directly by event, and `settings.json`, under its key `hooks`, in that order of precedence; the folder of the user is `~/.factory`, and a project has `.factory` (*documented*).
- Groups of one event are concatenated across files and levels, except that "an event defined in `hooks.json` replaces the same event in that directory's `settings.json`" (*documented*). `/hooks` saves to `hooks.json` and lists `settings.local.json` read-only; config sync never publishes `settings.local.json` (*documented*).
- So Blossom writes `~/.factory/settings.local.json`: in `settings.json` its hooks would be replaced by any event of the user's `hooks.json`, and in `hooks.json` they would replace the user's events of `settings.json`. `settings.local.json` replaces nothing and is replaced by nothing.
- `hooksDisabled: true` inside `hooks` turns hooks off (*documented*). Blossom leaves such a file alone and says why. Droid accepts comments in these files (*documented*); Blossom does not keep them, so it leaves such a file alone too.
- Droid reloads hooks when a settings file changes (*documented*). The TUI runs no hooks in a folder that is not trusted (*documented*).

### How a command hook runs

- Only `command` hooks run, with `/bin/sh -c` on macOS, the payload on standard input, `FACTORY_PROJECT_DIR`, `DROID_PROJECT_DIR` and `CLAUDE_PROJECT_DIR` in their environment, and a `timeout` of 60 seconds by default (*documented*). So `$PPID` of the shell is the process of Droid.
- Exit 2 blocks where the event can; JSON on standard output with a known field decides; plain output is a success (*documented*). Every hook of Blossom sends what `curl` receives to `/dev/null`.

### The payload

Every payload carries `session_id`, `transcript_path`, `cwd`, `permission_mode`, `hook_event_name`, and `message_id` when there is one (*documented*).

| Event | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `UserPromptSubmit` | `prompt`, `has_images`, `session_title` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_name`, `tool_input` | The tool in use; a step |
| `PostToolUse` | `tool_name`, `tool_input`, `tool_response`; not fired for a call that ends in an error | The step completed |
| `Notification` | `message`, `notification_type`: `permission_prompt`, `idle_prompt` when the user stops a turn, `elicitation_dialog` | Needs you on `permission_prompt` and `elicitation_dialog`; done on `idle_prompt` |
| `Stop` | `stop_hook_active`, `tool_execution_count`, `elapsed_time`; not fired when the user stops the turn | Done; calls still running fail |
| `SessionEnd` | `reason`, `session_duration_ms`, `message_count` | Closed |
| `SubagentStop`, `PreCompact`, `SessionStart` | `SubagentStop` without `agent_type` | Not installed |
| `PermissionRequest` | "Ignored and reported" | Not installed: it would be reported at each start |

The tools: `Execute`, `Read`, `Edit`, `Create`, `ApplyPatch`, `LS`, `Glob`, `Grep`, `Task`, `FetchUrl`, `WebSearch`, and the tools of MCP servers (*documented*). The input of `Execute` holds `command` and that of `Create` `file_path` and `content` (*documented*: examples); `Edit` has a `file_path`, which `ApplyPatch` has not (*documented*, said of `ApplyPatch`).

### Why permissions are not answered

Droid has no `PermissionRequest`. `PreToolUse` takes `permissionDecision`, and `allow` "runs the call without the permission prompt, even where the session's autonomy level would have asked" (*documented*); it runs on every call, so holding it would allow what Droid was going to ask and what it was not. The adapter only observes, and the notification of a permission prompt or an elicitation makes the session need you.

### Subagents

A Task subagent has a session of its own, whose `SessionStart` names `calling_session_id`; `UserPromptSubmit` does not run in it, and `SubagentStop` runs in the parent without `agent_type` (*documented*). Subagents are not counted. That the calls of a subagent send `PreToolUse` with its own `session_id`, and so show as a session of their own while it works, is *supposed*.

### The hooks of Claude Code

Droid names no reading of the settings of Claude Code: an exact matcher takes the names of the tools of Claude Code, and its plugins may carry `.claude-plugin` (*documented*). The guard of the hooks of Claude Code is not extended; `FACTORY_PROJECT_DIR` is the variable to test if that changes.

## Decisions

- The hooks go into `~/.factory/settings.local.json`, merged after the user's; a file whose `hooks` set `"hooksDisabled": true` is left alone.
- No permission is answered from the notch; a permission prompt or an elicitation is shown as a session that needs you.
- The tile shows initials on `#f2f2f0` with black: Simple Icons 16.39.0 has no mark of Factory.

## Not verified

1. That the calls of a Task subagent show as a session of their own.
2. That a `hooksDisabled` of `hooks.json` or `settings.json` stops these hooks too; Blossom reads only `settings.local.json`.
3. That `Edit` carries `file_path`.
