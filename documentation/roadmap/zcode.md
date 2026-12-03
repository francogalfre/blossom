# Phase 33: ZCode adapter

## Goal

ZCode, the desktop app of Z.ai and its command `zcode`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, where it runs, and its permission prompts answered with Allow and Reject from the notch.

**State: built, from the documentation.** The adapter is in `adapters/zcode`, connected with one click like the others, and was never run against a real ZCode: nothing below is *tested*. It is the tracker of the SDK that reads the format of Claude Code, and the first agent whose hooks Blossom nests under a key of their own, `hooks.events`, beside a switch, `hooks.enabled`. What a run must show is in "Not verified" and in the checks of [../../adapters/zcode/README.md](../../adapters/zcode/README.md#checks-by-hand).

## How it was researched

ZCode was not installed or run, and nothing under `~/.zcode` was read. Only its documentation was read, on 2 December 2026: [Hooks](https://zcode.z.ai/en/docs/hooks). A statement marked *documented* is on that page; one marked *supposed* is an inference.

## ZCode hooks

### The file

- User hooks are in `~/.zcode/cli/config.json`; those of a workspace in `<project>/.zcode/config.json` or `<project>/zcode.json`, and need a review; plugins bring `hooks/hooks.json`; `.claude/settings.json` and `.agents/settings.json` are listed as Legacy and run only once imported (*documented*). Blossom writes the file of the user; the others are never touched.
- The shape: `hooks.enabled`, `hooks.timeoutMs`, `hooks.maxOutputBytes`, and the events under `hooks.events`, each a list of groups with an optional `matcher` and a list `hooks`. "Enabling a hook in Settings writes `hooks.enabled: true` automatically; keep this field when editing the configuration by hand" (*documented*). That the hooks do not run without it is *supposed* from that sentence.
- A `matcher` missing or `*` matches everything, and an empty one "prevents the whole configuration file from loading" (*documented*). Blossom's groups have no `matcher`.
- A session reads the hooks when it starts; `/reload` reads them again (*documented*). User hooks need no review (*documented*).

### How a command hook runs

- The runner `process` starts `command` with `args` without a shell; the runner `command` "passes the whole string to the system shell" (*documented*). Blossom uses `command`, so the hooks are the shell commands of the other agents. Which shell is *supposed* to be `sh`, `bash` or `zsh`.
- `timeoutMs` is in milliseconds, the compatible `timeout` in seconds, 60000 ms by default (*documented*). The hook of `PermissionRequest` names `timeout: 55` and gives up at fifty seconds, below that default whatever the precedence of a `timeoutMs` of the whole file, which the page does not give.
- Exit 0 with empty output is success, 2 blocks, any other status is a failure that lets the operation go on; a hook can be turned off with `enabled: false` (*documented*).

### The payload

One line of JSON with `session_id`, `transcript_path`, `cwd`, `permission_mode`, `hook_event_name` and `agent_type`, and the fields of each event: `prompt`; `tool_name`, `tool_input`, `tool_use_id`; `permission_suggestions` when available; `tool_response`; `error`, `error_details`, `is_interrupt`; `stop_hook_active`, `last_assistant_message` (*documented*). `transcript_path` is a temporary file removed after the hook (*documented*): the SDK only requires it as text and never opens it. The variables `ZCODE_PROJECT_DIR`, `ZCODE_SESSION_ID`, `CLAUDE_PROJECT_DIR` and `CLAUDE_SESSION_ID` are set (*documented*).

| Event | The adapter reports |
|---|---|
| `UserPromptSubmit` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | The tool in use; a step |
| `PermissionRequest` | A request in the panel; "only fires when confirmation is needed" (*documented*) |
| `PostToolUse`, `PostToolUseFailure` | The step completed or failed |
| `Stop` | Done |
| `SessionStart` | Not installed |

The only tool input the page shows is that of `Write`, `file_path` and `content`; `Agent` and `Task` match each other, and `ApplyPatch` is matched by `Write` and `Edit` (*documented*). So `Write` carries its content in a request and any other tool its title alone.

### Permissions

`PermissionRequest` answers with `hookSpecificOutput.decision.behavior`, `allow` or `deny` with a `message`, as in Claude Code; `decision` also takes `updatedInput` and `updatedPermissions` (*documented*). The adapter holds the hook fifty seconds at most with the rules of the Claude Code adapter.

### The end of a session

ZCode has no `SessionEnd`. A session leaves when the process its hooks name, the parent of their shell, is gone. That this process ends with the session, and not with the app, is *supposed*.

### The hooks of Claude Code

ZCode lists the hooks of `.claude/settings.json` without running them, until the user imports them (*documented*). Imported, the hooks Blossom installs for Claude Code would post the sessions of ZCode as sessions of Claude Code: their payload carries `transcript_path`. Their guard could end at `ZCODE_SESSION_ID`, but that changes the hook of every user of Claude Code and makes each one repair it, for a step only the user takes; it is not done, and the guide of the adapter says not to import them.

## Decisions

- The hooks go into `~/.zcode/cli/config.json`, under `hooks.events` after the user's groups, with `"enabled": true` added when it is missing. A file whose `hooks.enabled` is `false` is left alone. Disconnect takes the switch out only when nothing else is left in `hooks`.
- Allow and Reject answer a permission from the notch, held fifty seconds.
- The tile shows initials on `#f2f2f0` with black. Simple Icons 16.39.0 has `zdotai`, the mark of Z.ai, the company, not one of ZCode.

## Not verified

1. That `zcode` is on the `PATH` of a Mac with ZCode.
2. That the parent of the shell of a hook ends with its session.
3. That the shell of the runner `command` is a POSIX shell.
4. That `timeout` of a hook holds against a smaller `timeoutMs` of the file.
5. What ZCode shows while the hook of `PermissionRequest` waits.
6. That suggestions take the shape of Claude Code.
