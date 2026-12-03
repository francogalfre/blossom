# Phase 30: Qoder CLI adapter

## Goal

Qoder CLI, the program `qoder`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, how many subagents run, the terminal it runs in, and its permission prompts answered with Allow and Reject from the notch.

**State: built, from the documentation.** The adapter is in `adapters/qoder`, connected with one click like the others, and was never run against a real Qoder CLI: nothing below is *tested*. It is the first agent whose hooks are read by the piece of the SDK that reads the format of Claude Code, `sdks/adapter/source/format`, with the names of its own tools. What a run must show is in "Not verified" and in the checks of [../../adapters/qoder/README.md](../../adapters/qoder/README.md#checks-by-hand).

## How it was researched

Qoder CLI was not installed or run, and nothing under `~/.qoder` was read. Qoder CLI is not open source, so only its documentation was read, on 2 December 2026: [Hooks](https://docs.qoder.com/cli/hooks), [Hooks reference](https://docs.qoder.com/cli/hooks-reference), [Settings](https://docs.qoder.com/cli/settings), [Settings reference](https://docs.qoder.com/cli/settings-reference), [Permissions](https://docs.qoder.com/cli/permissions), [Subagents](https://docs.qoder.com/cli/subagent), [Tools](https://docs.qoder.com/cli/tools), [Sessions](https://docs.qoder.com/cli/sessions), [Installation](https://docs.qoder.com/cli/installation), [User input](https://docs.qoder.com/cli/sdk/user-input), and the hooks of the IDE and of the desktop app, [IDE hooks](https://docs.qoder.com/extensions/hooks) and [Qoder hooks](https://docs.qoder.com/qoder/hooks). A statement marked *documented* is on those pages; one marked *supposed* is an inference.

## Qoder CLI hooks

### The file

- Hooks are the object `hooks` of `~/.qoder/settings.json`, the settings of the user, and of `.qoder/settings.json` and `.qoder/settings.local.json` of a project; "all three sources are loaded and merged together" (*documented*). Blossom merges its hooks into the file of the user after theirs, with the code that does it for Claude Code; the files of a project are never touched.
- The shape is that of Claude Code: each event holds groups with an optional `matcher`, all tools when it is missing, and a list `hooks` of handlers, `command`, `http`, `prompt` or `agent`; a `command` takes `timeout` in seconds, 600 by default (*documented*). Blossom's groups have no `matcher`.
- The settings accept `//` comments (*documented*); Blossom refuses to edit such a file and says why.
- A change takes effect at once (*documented*). `QODER_CONFIG_DIR` moves the folder (*documented*); Blossom writes the default one.
- In a folder that is not trusted, the settings of the project are not loaded and "Hooks are directly blocked in interactive sessions" (*documented*). Whether that blocks the hooks of the user too is not said; the row of the agent says nothing of it until a check does.
- A key that turns every hook off is not documented. Blossom does not look for one.

### How a command hook runs

- With `bash -c "<command>"`, the payload on standard input, `QODER_PROJECT_DIR` in its environment (*documented*). That the shell's parent is the process of Qoder CLI, so `$PPID` names it, is *supposed*.
- Exit 0 and JSON on standard output decide; exit 2 blocks the events that can block, and any other status is ignored (*documented*). `hookSpecificOutput` must hold `hookEventName`, or the whole output is refused (*documented*).
- Text printed by a hook of `SessionStart` or `UserPromptSubmit` goes into the context (*documented*), so every hook of Blossom sends what `curl` receives to `/dev/null`, but that of `PermissionRequest`, which prints the answer of the adapter or nothing.

### The payload

Every payload holds `session_id`, `transcript_path`, `cwd`, `hook_event_name`, and `permission_mode`, `agent_id` and `agent_type` when the event has them (*documented*).

| Event | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `UserPromptSubmit` | `prompt` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_name`, `tool_input`, `tool_use_id` | The tool in use; a step. `AskUserQuestion` and `ExitPlanMode` need you |
| `PermissionRequest` | `tool_name`, `tool_input`, `permission_suggestions`, no `tool_use_id` in the example | A request in the panel |
| `PostToolUse`, `PostToolUseFailure` | the fields of `PreToolUse`, with `tool_response`, or `error`, `error_type` and `is_interrupt` | The step completed or failed; a request for that call leaves the panel |
| `Notification` | `notification_type`: `permission_prompt`, `idle_prompt`, `auth_success`, `elicitation_dialog`, `elicitation_response`, `elicitation_complete` | Needs you on `permission_prompt` and `elicitation_dialog`; done on `idle_prompt` |
| `SubagentStart`, `SubagentStop` | `agent_id`, `agent_type` | One more subagent, one fewer |
| `Stop` | `stop_hook_active`, `last_assistant_message` | Done |
| `StopFailure` | `error_type`, `error`, `error_details` | Failed |
| `SessionEnd` | `reason` | Closed |
| The other events of the 25 the page lists, among them `SessionStart`, `PermissionDenied`, `Elicitation` and `ElicitationResult` | | Not installed |

The tools carry the names of Claude Code: `Read`, `Edit`, `Write`, `Bash`, `Grep`, `Glob`, `WebFetch`, `WebSearch`, `Agent`, `NotebookEdit`, `Skill`, `AskUserQuestion`, `EnterPlanMode`, `ExitPlanMode`, and `mcp__<server>__<tool>` (*documented*: Permissions). The input of `Bash` holds `command`, and that of `Write` `file_path` and `content` (*documented*: examples of the hooks page); `file_path` is the argument of the tools of files (*documented*). The fields of `Edit` are not shown, so an edit carries its title alone in a request.

### Permissions

`PermissionRequest` runs when the permission pipeline would ask; it answers with `hookSpecificOutput.decision.behavior`, `allow`, with an optional `updatedInput` and `updatedPermissions`, or `deny`, with an optional `message` and `interrupt`; `ask` is not taken there (*documented*). A hook that prints nothing leaves the prompt of the terminal. The adapter holds the hook sixty seconds at most, with the rules of the Claude Code adapter, and the hook names a timeout of 65 seconds, below the default. `permission_suggestions` is an empty list in the example, so Always is offered only for suggestions in the shape of Claude Code, which is *supposed* to be the one Qoder CLI reads back.

### The IDE, the plugin and the desktop app

The IDE and the JetBrains plugin of Qoder read the same `~/.qoder/settings.json`, run only the events they support, and answer a permission with `hookSpecificOutput.permissionDecision`, another shape (*documented*: IDE hooks). Their hooks get `QODER_SESSION_ID`, `QODER_TOOL_NAME`, `QODER_CWD`, `QODER_TRANSCRIPT_PATH` and `QODER_TOOL_INPUT_FILE_PATH`; the hooks of the CLI get `QODER_PROJECT_DIR` (*documented*). So every hook of Blossom ends before it posts when `QODER_CWD` has a value. The desktop app says it runs hooks "compatible with Qoder CLI", with the same events and handlers (*documented*: Qoder hooks); its sessions are *supposed* to show as sessions of Qoder CLI, with no terminal.

### The hooks of Claude Code

The documentation of Qoder CLI names no reading of `~/.claude/settings.json`. So the hooks Blossom puts there for Claude Code are *supposed* never to run in Qoder CLI, and the guard of those hooks is not extended. If Qoder CLI ever loads them, `QODER_PROJECT_DIR`, which it documents for every hook, is the variable to test there.

## Decisions

- The hooks go into `~/.qoder/settings.json`, merged after the user's, never into the files of a project.
- The adapter is the tracker of the SDK with the names of the tools of Qoder CLI; a session starts with a prompt or a permission request.
- Allow and Reject answer a permission from the notch; questions, plans and elicitations are shown as a session that needs you.
- The tile shows initials on `#f2f2f0` with black: Simple Icons 16.39.0 has no mark of Qoder.

## Not verified

1. That the parent of the shell of a hook is the process of Qoder CLI for the whole session.
2. That every payload carries `transcript_path`; the adapter drops one without it.
3. That the events of a subagent carry its `agent_id`, so its calls are not steps of the session.
4. That `Edit` takes `file_path`, `old_string` and `new_string`; until a run shows it, an edit carries no content.
5. That suggestions and `updatedPermissions` take the shape of Claude Code.
6. That only the IDE and the plugin set `QODER_CWD`.
7. That a hook of `PermissionRequest` may hold sixty seconds without Qoder CLI giving up first.
8. That the hooks of the user run in a folder that is not trusted.
