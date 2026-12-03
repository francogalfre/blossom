# Phase 21: Grok Build adapter

## Goal

Grok Build, the program `grok` of xAI, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps and how many subagents run, and a session that needs you while Grok Build shows a permission prompt or asks a question.

**State: built, from the source only.** The adapter is in `adapters/grok`, connected with one click like the others, and was never run against a real Grok Build: nothing below is *tested*. What rests on the source and what is supposed is in "What was built", and what a run must show is in "Not verified" and in the checks of [../../adapters/grok/README.md](../../adapters/grok/README.md#checks-by-hand).

## How it was researched

Grok Build was not installed or run, and nothing under `~/.grok` was read. Grok Build is open source under Apache-2.0, [xai-org/grok-build](https://github.com/xai-org/grok-build), a Rust tree synced from a monorepo. Everything below was read at commit `2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8` of 29 September 2026, whose `SOURCE_REV` is `559751fdcec02d413e4c57c8832ab275e4f44980` and whose pager is release 1.0.45:

- the guide `crates/codegen/xai-grok-pager/docs/user-guide/10-hooks.md`, marked *guide*;
- the code that implements it, marked *source* with the file: `crates/codegen/xai-grok-hooks` (`event.rs`, `config.rs`, `env_expand.rs`, `discovery.rs`, `runner/command.rs`), `xai-grok-config/src/global_hook_sources.rs`, the session in `xai-grok-shell/src/session/acp_session_impl` and `acp_session/hooks.rs`, the subagents in `xai-grok-shell/src/agent/subagent`, the tools in `xai-grok-tools/src`, and the installer `xai-grok-pager/scripts/install.sh`.

A statement marked *supposed* is an inference from the others. Nothing is marked *tested*.

## The mechanisms

| Mechanism | Sessions it sees | Permissions and questions | Verdict |
|---|---|---|---|
| Hooks, `command` or `http`, from `~/.grok/hooks/*.json` and other sources (*guide*) | Every session of the user, the subagents in sessions of their own (*source*) | `PreToolUse` can deny or force the prompt with `ask`; "an `allow` means only 'not blocked'" (*guide*, `runner/command.rs`) | Chosen |
| Agent Client Protocol, `grok agent stdio` | The sessions its client creates | Answered by the client | Not the user's terminal sessions |
| Session files under `~/.grok` | Every session | | Against the rule that no turn state is read from transcripts where hooks exist |

## Grok Build hooks

### Where hooks come from

- Every `*.json` of `~/.grok/hooks` that is not hidden and not a backup, always trusted (*guide*; *source*: `global_hook_sources.rs`, `is_direct_hook_json_name`). A file of Blossom's own, `~/.grok/hooks/blossom.json`, adds hooks without touching any file of the user. The temporary file of the atomic write, `.blossom.json.blossom-<pid>`, starts with a dot and is never loaded.
- `GROK_HOME` replaces `~/.grok` (*guide*; *source*: `resolve_global_hook_sources` takes the home of Grok as given).
- The shape is the grouped shape of Claude Code: `{"hooks": {"<Event>": [{"matcher": "…", "hooks": [{"type": "command", "command": "…", "timeout": 10}]}]}}`. An empty matcher matches everything. A file without `hooks`, such as `{}`, loads no hook and no error (*source*: `config.rs`, `parse_hook_file`). Unknown event names are skipped with a warning.
- Grok Build also loads `~/.claude/settings.json`, `settings.local.json` and `~/.cursor/hooks.json`, always trusted, unless `[compat.claude] hooks = false` or `[compat.cursor] hooks = false` (*guide*; *source*: `discovery.rs`). See "The hooks of Claude Code and of the Cursor CLI".
- Project hooks, `.grok/hooks/*.json` of a folder, run once the folder is trusted with `/hooks-trust` or `--trust` (*guide*).
- `allow_managed_hooks_only` in a policy file skips every hook but the enforced ones (*guide*).

### How a command hook runs

- A command with a space, `|`, `&`, `;`, `>`, `<` or `$` runs as `sh -c <command>` in the root of the workspace, with the payload written whole on standard input, which is then closed (*source*: `runner/command.rs`). The shell's parent is the process of Grok Build that runs the session (*source*); that this is the `grok` of the terminal is *supposed*.
- Before it runs, a command that names a variable as `$NAME` or `${NAME}` that Grok Build does not have in its environment is refused: "hook not executed: required env var(s) not set", a failure shown in the scrollback. A form with a modifier, such as `${PPID-}`, is left to the shell (*source*: `find_unresolved_env_vars`). When it loads a file, Grok Build writes the value of the variables it has into the command, `$HOME` included (*source*: `env_expand.rs`).
- Every hook gets `GROK_HOOK_EVENT`, `GROK_HOOK_NAME`, `GROK_SESSION_ID`, `GROK_WORKSPACE_ROOT` and `CLAUDE_PROJECT_DIR`, which a hook's own `env` cannot override (*guide*, *source*).
- Exit 0 with nothing printed lets every event go on. Standard output is read on `PreToolUse` (a decision), `PostToolUse` (words for the model, a replacement of the output), `UserPromptSubmit`, `Stop` and `SubagentStop`; exit 2 denies, blocks or keeps the agent working. Any other failure, a timeout included, is recorded and ignored (*guide*; *source*: `parse_blocking_result` and its siblings).
- The timeout is 5 seconds, 30 for `UserPromptSubmit` and 600 for `Stop`, `SubagentStop` and `PostToolUse` (*guide*).
- On macOS no sandbox is applied to a hook: the filter of the network of a child is for Linux alone (*source*: `xai-grok-sandbox/src/child_net.rs`).

### The payload

One JSON object, camelCase, with `hookEventName` (the event of Grok Build, `pre_tool_use`), `sessionId`, `cwd`, `workspaceRoot`, `timestamp`, `permissionMode`, and `promptId` on the events of a turn; snake_case copies `hook_event_name` (the event of Claude Code, `PreToolUse`), `session_id`, `tool_name`, `tool_input`, `tool_use_id`, `tool_response` and others are added (*source*: `event.rs`, `HookEventEnvelope::to_hook_json`).

| Event | Its fields (*source*: `HookPayload`) | The adapter reports |
|---|---|---|
| `SessionStart` | `source`, `modelId`, `agentType`; not for a subagent | Not installed: a session shows when it starts working |
| `UserPromptSubmit` | `prompt`, `subagentType` | Working, the session started if it was unknown; the title, the folder, the turn |
| `PreToolUse` | `toolName`, `toolUseId`, `toolInput`, `toolInputTruncated`, `subagentType` | The tool in use; a step |
| `PostToolUse`, `PostToolUseFailure` | the same, with `toolResult` or `error` | The step of that `toolUseId` completed or failed |
| `PermissionDenied` | `toolName`, `toolUseId`, `toolInput` | The step failed; working again |
| `Notification` | `notificationType`, `message`, `title`, `level` | `permission_prompt` and `elicitation_dialog`: needs you; `idle_prompt`: the turn ends |
| `SubagentStart` | `subagentId`, `subagentType`, `description`, from the session that starts it | One more subagent |
| `SubagentStop` | `phase`, `subagentId`, `subagentType`, from the subagent's own session | One fewer |
| `Stop` | `reason`, `stopHookActive`, `lastAssistantMessage`, `backgroundTasks`, `sessionCrons` | Done when `reason` is `end_turn` |
| `StopFailure` | `error`, `errorDetails`, `subagentType` | Failed |
| `StopCancelled` | `reason`, `cancelledBy`, `cancelTrigger`, `subagentType` | Done |
| `SessionEnd` | `reason`, `subagentType` | Closed, or one fewer subagent |
| `PreCompact`, `PostCompact` | `source` | Not installed |

- `permission_prompt` is sent by the session that owns the permission manager when a prompt is really shown, and also for the approval of a plan; `elicitation_dialog` when `ask_user_question` asks; `idle_prompt` about a minute after a session that ended a turn goes idle; `task_complete` when a background task completes (*source*: `updates.rs`, `spawn.rs`, `extensions/idle_prompt.rs`, `notification_bridge.rs`).
- A subagent runs as a session of its own, whose identifier is the `subagentId` of `SubagentStart`; its events carry `subagentType` (*source*: `agent/subagent/handle_request.rs`, `stop_gate.rs`; *guide*).
- A turn reports at most one of `Stop`, `StopFailure` and `StopCancelled`; a cancelled turn's report can arrive after the next prompt; a `Stop` with another `reason` fires when the session closes; some turns report none, and `idle_prompt` settles them (*guide*).

### Permissions

`PreToolUse` runs before the gate of plan mode and the permission prompt. Its decisions are `allow`, which only means not blocked, `deny`, `ask`, which forces the prompt, and `defer` (*guide*). No hook output approves a call, so Blossom cannot answer a permission of Grok Build; it shows that the session needs you, from `permission_prompt`.

### Questions

`ask_user_question` asks the user and sends `elicitation_dialog` (*source*: `spawn.rs`). No hook carries an answer.

### The hooks of Claude Code and of the Cursor CLI

- Grok Build runs the hooks Blossom writes in `~/.claude/settings.json` and `~/.cursor/hooks.json` (*guide*, *source*). They post to the sockets of the Claude Code and Cursor CLI adapters; this adapter never receives them, so it counts nothing twice.
- The hooks of the Cursor CLI send only a payload that begins with `conversation_id` and names an event of Cursor, which a payload of Grok Build is not: they send nothing (*supposed*, from the commands of `adapters/cursor/hooks.json`).
- A payload of Grok Build carries `session_id` and `hook_event_name` with the names of Claude Code, and `transcript_path` when the session has a transcript (*source*: `SNAKE_CASE_ALIASES`), what the Claude Code adapter reads. The hooks of Claude Code end before `curl` when `GROK_HOOK_EVENT` has a value, which Grok Build sets for every hook, so a session of Grok Build shows once, as Grok Build; see "Other agents that run these hooks" in [adapter.md](adapter.md).
- Those hooks used to name `$CLAUDE_PID` and `$process` without a modifier, and `process=` follows a `)` that the check of Grok Build does not take for the start of a statement, so Grok Build could refuse to start them unless it had `CLAUDE_PID`, and record each refusal as a failed hook in its scrollback (*source*: `find_unresolved_env_vars`, `find_local_shell_assignments`). They now name every variable but `HOME` with a modifier, `${CLAUDE_PID-}` and `${process-}`, which a test of the Claude Code adapter checks, so Grok Build starts them and they stand aside by `GROK_HOOK_EVENT`. `PermissionRequest`, which Grok Build does not know, is skipped, so its hold of 60 seconds never happens.

## Shape of the adapter

1. A process Blossom launches, listening on `~/Library/Application Support/Blossom/grok/socket` with the rules of [../decisions/socket.md](../decisions/socket.md).
2. One file of Blossom's own, `~/.grok/hooks/blossom.json`, with twelve events: `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PermissionDenied`, `Notification`, `SubagentStart`, `SubagentStop`, `Stop`, `StopFailure`, `StopCancelled`, `SessionEnd`. One group without a matcher each, with one `command` and no `timeout`.
3. Each command is the one of the Copilot CLI adapter: it wraps the payload as `{"event":"<its event>","payload":<the payload>}`, runs `/usr/bin/curl -q`, sends all it writes to `/dev/null` and ends with `|| /usr/bin/true`. It names `$HOME`, which Grok Build always has, and `${PPID-}`, which it leaves to the shell, and no other variable.
4. The adapter keeps the session, the turn, the call, the title, the tool and the words of its step, the folder, the type of a notification, the subagent and the reason of a stop; the rest is dropped at once.
5. The adapter never sends `elicitation/create` or `session/request_permission`.
6. The hook of `UserPromptSubmit` also runs `terminalCapture` of the SDK before the payload is wrapped, and sends what it finds with `terminalHeaders`; see [../decisions/place.md](../decisions/place.md). Grok Build starts `sh -c` with its own environment and the variables of the hook added, detached from the terminal, and with no sandbox on macOS (*source*: `runner/command.rs`), so the device comes from Grok Build or a process above it. Every variable of the capture is a form with a modifier, `${TERM_PROGRAM-}`, which `find_unresolved_env_vars` does not refuse and the load of the file leaves to the shell instead of writing its value into the command (*source*: `env_expand.rs`, `mask_modifier_forms`), so no value of the environment becomes text the shell parses. The test that only `HOME` is named without a default covers the capture too.

## Decisions

Provisional, listed under "Grok Build adapter" in the provisional decisions of [README.md](README.md):

1. Hooks, observing; no answer from the notch, since no hook can approve.
2. Blossom's own file `~/.grok/hooks/blossom.json`, with the grouped shape of Claude Code, written, inspected and taken out by the code every hooks file goes through. Disconnect leaves `{}` in it and does not delete it.
3. The whole payload, wrapped with the event the hook is installed on, as for Copilot CLI, so the event never comes from text the payload carries.
4. `GROK_HOME` is not followed. `grok` is looked for in the `PATH`, the usual folders and `~/.grok/bin`.
5. Identifier `grok`, program `grok`, commit scope `adapter`. The tile is named "Grok Build", on `#f2f2f0` with a black mark, and shows initials: Simple Icons 16.39.0, the version the catalog uses, has no logo of Grok or of xAI.
6. A cancelled turn is done, not failed: the user stopped it.

## What was built

What holds because the source says so, never seen in a run:

- The file loads from `~/.grok/hooks`, always trusted, and `{}` loads as no hooks.
- A hook runs with `sh -c`, the payload on standard input, the workspace root as its folder; exit 0 with nothing printed changes nothing; `$HOME` is written in at load and `${PPID-}` is left to the shell.
- The events, their names and their fields in the table above, `toolUseId` on every tool event and `promptId` on the events of a turn.
- `SubagentStart` comes from the parent with the identifier of the child, and the child's events carry `subagentType`.
- The input fields `description` of `run_terminal_command` and `spawn_subagent`, `target_file` of `read_file`, `file_path` of `search_replace` and `write` (*source*: the input types in `xai-grok-tools`). Tool names come from the default set of tools; another set, or a renamed field, falls back to a label.

What is supposed, and what the adapter does so as not to break if it is wrong:

- `$PPID` is the `grok` of the terminal for the whole session. If not, the adapter never watches a process, or watches one that outlives the session, and the tile leaves at `SessionEnd` or when it is dismissed.
- The parent's `SubagentStart` and the child's events agree on the identifier. If not, the count rises and falls to zero at the end of the turn.
- `permission_prompt` comes from the session the user sees. If it came from a subagent, the session would not turn amber.

## Not verified

The checks of [../../adapters/grok/README.md](../../adapters/grok/README.md#checks-by-hand) cover them, starting with the raw payloads of a logger.

1. The payload of every event, as the source builds it.
2. The process of a hook.
3. The notifications of a permission and of a question, and `PermissionDenied` after a declined prompt.
4. The identifiers of a subagent.
5. What follows an interrupt.
6. The names of the fields of the tools.
7. That a session of Grok Build shows once, with Claude Code connected too.
8. That the hook of a prompt finds the terminal of the session within about 50 ms, and that Grok Build runs it without a failed hook in the scrollback.
