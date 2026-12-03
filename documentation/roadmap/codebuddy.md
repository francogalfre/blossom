# Phase 35: CodeBuddy Code adapter

## Goal

CodeBuddy Code, the program `codebuddy` of the npm package `@tencent-ai/codebuddy-code`, which its documentation also calls WorkBuddy Code CLI, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, the terminal it runs in, and when it waits for a permission.

**State: built, from the documentation, observing.** The adapter is in `adapters/codebuddy`, connected with one click like the others, and was never run against a real CodeBuddy Code: nothing below is *tested*. It is the tracker of the SDK that reads the format of Claude Code. Its permissions are answered in CodeBuddy Code. What a run must show is in "Not verified" and in the checks of [../../adapters/codebuddy/README.md](../../adapters/codebuddy/README.md#checks-by-hand).

## How it was researched

CodeBuddy Code was not installed or run, and nothing under `~/.codebuddy` was read. Only its documentation was read, on 2 December 2026: [Hooks Reference](https://www.codebuddy.ai/docs/cli/hooks), [Plugins Reference](https://www.codebuddy.ai/docs/cli/plugins-reference), [Settings](https://www.codebuddy.ai/docs/cli/settings) and [Environment variables](https://www.codebuddy.ai/docs/cli/env-vars). A statement marked *documented* is on those pages; one marked *supposed* is an inference.

## CodeBuddy Code hooks

### The file

- Hooks are the key `hooks` of `~/.codebuddy/settings.json`, of `<project>/.codebuddy/settings.json` and of `<project>/.codebuddy/settings.local.json`, merged, not overwritten (*documented*). Blossom writes the file of the user, merged after the user's hooks; the files of a project are never touched.
- The shape is that of Claude Code, with `command` and `prompt` hooks and an optional `timeout` in seconds, 60 by default (*documented*). Blossom's groups have no `matcher`.
- `disableAllHooks` turns every hook off (*documented*: Settings). Blossom leaves such a file alone and says why.
- CodeBuddy Code takes a snapshot of the hooks at startup, warns when the file changes and applies changes only after a review in `/hooks` (*documented*). The row of the agent in Settings says so.

### How a command hook runs

- With the shell of the user, `$SHELL`, or `/bin/sh`; `CODEBUDDY_CODE_SHELL` overrides it with bash, zsh or sh; the payload on standard input; `CODEBUDDY_PROJECT_DIR` in its environment (*documented*). That the parent of the shell is the process of CodeBuddy Code is *supposed*.
- Exit 0 succeeds, 2 blocks, any other status is a non-blocking error (*documented*).

### The payload

Every payload carries `session_id`, `transcript_path`, `cwd`, `permission_mode` and `hook_event_name`, and `generation_id` when it is known (*documented*).

| Event | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `UserPromptSubmit` | `prompt` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_name`, `tool_input` | The tool in use; a step |
| `PostToolUse` | `tool_name`, `tool_input`, `tool_response` | The step completed |
| `PostToolUseFailure` | listed as "after a tool call fails" (*documented*: Plugins Reference); its fields are not shown | The step failed |
| `Notification` | `message`, `notification_type`: `permission_prompt`, `idle_prompt` after 60 seconds, `auth_success`, `elicitation_dialog` not yet supported | Needs you on `permission_prompt`; done on `idle_prompt` |
| `Stop` | `stop_hook_active` | Done |
| `StopFailure` | listed as the end of a turn on an error of the API; its fields are not shown | Failed |
| `SessionEnd` | `reason` | Closed |
| `PermissionRequest`, `SubagentStart`, `SubagentStop` and the other events of the list | Listed without their fields | Not installed |

The tools carry the names of Claude Code: `Task`, `Bash`, `Glob`, `Grep`, `Read`, `Edit`, `Write`, `WebFetch`, `WebSearch`, and `mcp__<server>__<tool>` (*documented*). The input of `Write`, `file_path` and `content`, is the one shown.

### Why permissions are not answered

`PermissionRequest` is listed, "when the permission dialog appears", without its input or its answer. `PreToolUse` documents `permissionDecision`, whose `allow` will "bypass the permission system and execute the tool directly", but it runs on every call: holding it to answer from the notch would allow the calls CodeBuddy Code was going to ask about and the ones it was not, the reason another adapter answers nothing either. So the adapter only observes, and the notification of a permission prompt makes the session need you.

### The hooks of Claude Code

The documentation names no reading of the settings of Claude Code, only its plugins and the variables of its plugins. The guard of the hooks of Claude Code is not extended for CodeBuddy Code; `CODEBUDDY_PROJECT_DIR` is the variable to test if that changes.

## Decisions

- The hooks go into `~/.codebuddy/settings.json`, merged after the user's; a file with `"disableAllHooks": true` is left alone.
- No permission is answered from the notch; a permission prompt is shown as a session that needs you.
- The tile shows the mark `codebuddy` of Simple Icons 16.39.0, added to the catalog, on `#6c4dff` with white, and is named "CodeBuddy Code".

## Not verified

1. That the parent of the shell of a hook is the process of CodeBuddy Code for the whole session.
2. That `PostToolUseFailure` and `StopFailure` carry the fields of the other events and `tool_name`.
3. That every permission prompt sends a `Notification` of `permission_prompt`.
4. That the IDE and the plugins of CodeBuddy do not run the hooks of `~/.codebuddy/settings.json`.
