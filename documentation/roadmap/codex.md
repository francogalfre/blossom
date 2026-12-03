# Phase 13: Codex adapter

## Goal

Codex, the coding agent of OpenAI, shows up in the notch next to Claude Code: its sessions with their status, and its approval requests, answered from Blossom where Codex lets a program outside it answer them.

The maintainer asked for a second real adapter. Its provisional decisions are listed in [README.md](README.md#provisional-decisions) under "Provisional decisions".

## How it was researched

Not run against a real Codex. Every statement below comes from reading, and none from a run:

- the source of Codex at the tag `rust-v0.172.0`, the latest stable release on 1 December 2026 (published 24 November), read with `gh api` and `curl` from `github.com/openai/codex`;
- the documentation at `learn.chatgpt.com/docs`, which `developers.openai.com/codex` redirects to, read on 1 December 2026. Its hooks page says it is "the release behavior reference" and that the schemas of `main` may hold fields a release does not.

A statement marked *source* was read in the code of `rust-v0.172.0`, with the file named from `codex-rs/`. One marked *documented* comes from the documentation, with the page named. One marked *supposed* is an inference from either and is not confirmed. Nothing is marked *tested*. The fixtures of the adapter's tests are written from the schemas in `codex-rs/hooks/schema/generated` at that tag and say so; none was captured from a run.

## The mechanisms

Codex exposes six ways to learn what it does. Only one of them reaches the sessions the user starts by hand and lets a program answer an approval.

| Mechanism | What it says | Sessions it sees | Approvals | Verdict |
|---|---|---|---|---|
| Hooks | Fourteen lifecycle events, each a command or MCP call that Codex runs and, for most, waits for | Every session of the user whose configuration holds the hooks: the terminal, `codex exec`, and the app server behind the desktop app and the IDE extension (*source*: `core/src/session/mod.rs`, `build_hooks_config`) | Seen, and answered: a `PermissionRequest` hook can allow or deny | Chosen |
| `notify` | One program run with a JSON argument when a turn completes, `agent-turn-complete`, and nothing else (*documented*: `config-file/config-advanced.md`; *source*: `hooks/src/legacy_notify.rs`) | Those of the user's configuration | None | Too little: no start, no failure, no approval. The source calls it legacy and plans its removal |
| `tui.notifications` | An escape sequence, OSC 9 or BEL, written to the terminal on `agent-turn-complete` and `approval-requested` (*documented*: `config-file/config-advanced.md`) | The terminal it runs in | Seen by the terminal emulator only | Not reachable by another process |
| `codex exec --json` | JSON lines on the standard output of a run: `thread.started`, `turn.started`, `turn.completed`, `turn.failed`, `item.*`, `error` (*documented*: `non-interactive-mode.md`; *source*: `exec/src/exec_events.rs`) | Only the run that the reading program started | None: `codex exec` runs with an approval policy set beforehand (*source*: `exec/src/lib.rs` sets `AskForApproval::Never`) | Not the user's sessions |
| App server | JSON-RPC: `thread/started`, `turn/started`, `turn/completed` with `completed`, `interrupted` or `failed`, and approval requests the client answers, `item/commandExecution/requestApproval` and `item/fileChange/requestApproval` (*documented*: `app-server.md`) | The threads loaded in that server. A plain `codex` runs a server of its own, inside its process; it attaches to another only when started with `--remote`, or to the experimental daemon (*documented*: `app-server.md`; *source*: `app-server-daemon/README.md`) | Seen and answered, by the client that holds the thread | Would make every terminal session start with `--remote`; documented as experimental and "not supported for production workloads" (`mcp-server.md`) |
| MCP server | Removed: "The `codex mcp-server` command ... have been removed" (*documented*: `mcp-server.md`) | | | Gone |

OpenTelemetry export (`[otel]`) also logs `codex.tool_decision` and counts approvals, but it batches what it sends and reports decisions after they are made (*documented*: `config-file/config-advanced.md`). The Codex SDK starts its own threads (*documented*: `codex-sdk.md`).

So the adapter does what the Claude Code adapter does: Codex runs a command hook on each event, the hook posts the event to a socket in the user's folder, and the adapter, which Blossom launches and which lives as long as Blossom, listens there.

## Codex hooks

The design copies Claude Code's, field for field where it can: the same event names, `session_id`, `hook_event_name`, `tool_name`, `tool_input`, `agent_id`, `agent_type`, and the same `hookSpecificOutput.decision` for a permission. The engine is even named `ClaudeHooksEngine` (*source*: `hooks/src/engine/mod.rs`). The differences are what this section is about.

### Where hooks come from, and trust

- Codex reads `hooks.json` next to each configuration layer: `/etc/codex/hooks.json`, `$CODEX_HOME/hooks.json` for the user, which is `~/.codex/hooks.json` when `CODEX_HOME` is not set, and `.codex/hooks.json` of a trusted project. The same hooks can be written inline under `[hooks]` in `config.toml` (*documented*: `hooks.md`, "Where Codex looks for hooks"; *source*: `hooks/src/engine/discovery.rs`, `load_hooks_json`). A `hooks.json` that is not valid JSON is skipped whole, with a warning (*source*: the same function).
- Hooks are on by default: the feature `hooks` is stable and enabled (*source*: `features/src/lib.rs`; *documented*: "Turn hooks off").
- **A hook the user did not review does not run.** Codex records trust against a hash of each hook's definition, in the user's `config.toml` under `[hooks.state."<key>"]`, and skips a hook whose hash is new or changed. The user reviews and trusts hooks in `/hooks` of the terminal, or in Settings > Hooks of the desktop app; at startup Codex warns when some wait for review (*documented*: "Review and trust hooks"; *source*: `discovery.rs`, `hook_trust_status`, and `hooks/src/config_rules.rs`). `--dangerously-bypass-hook-trust` runs them without that, for one invocation (*documented*).
- The key of a hook is the path of its file, its event, the position of its group and its position in the group (*source*: `hooks/src/lib.rs`, `hook_key`). Hooks added after the user's own, in a group of their own, leave the keys of the user's hooks, and so their trust, as they were (*supposed*, from that key).
- `allow_managed_hooks_only` in a managed `requirements.toml` skips every hook of the user (*documented*: "Managed hooks in local Codex").

### How a command hook runs

- Codex starts the command with the shell of the user and `-c`: `zsh -c`, `bash -c` or `sh -c`. On macOS a shell of another kind, such as fish, falls back to `zsh` (*source*: `core/src/session/mod.rs`, `build_hooks_config`; `core/src/shell.rs`, `derive_exec_args` with `use_login_shell` false; `shell-command/src/shell_detect.rs`). With no shell known it uses `$SHELL -lc` (*source*: `hooks/src/engine/command_runner.rs`, `build_command`).
- So the shell reads its own startup files before the command runs: `/etc/zshenv` and the `.zshenv` of `$ZDOTDIR`, `~/.zshenv` by default, for `zsh`, the file in `$BASH_ENV` for `bash`, and the login files, such as `.zprofile` or `.bash_profile`, in the fallback with `-lc`. What that file prints is part of what the hook prints (*supposed*, from how those shells start). That is the one piece of the user's configuration the hook cannot turn off; see "Security" below.
- The environment is the one Codex started with, captured when the session starts, minus a few credentials (*source*: `hooks/src/registry.rs`, `Hooks::new`; `protocol/src/shell_environment.rs`). Codex gives the hook no variable of its own: there is no `CLAUDE_PID` and no entrypoint.
- The command runs in the folder of the session, in a session and process group of its own, with the payload on standard input. On a timeout Codex kills the whole process group (*source*: `command_runner.rs`, `ProcessTreeGuard`).
- No sandbox wraps a hook: the command is started directly, with the environment of the session replayed into an empty one (*source*, at `rust-v0.173.0`: `command_runner.rs`, `build_command`). A session of its own has no controlling terminal, so the terminal of a session is that of Codex, the parent of the hook's shell, or of a process above it.
- The timeout defaults to 600 seconds. `SessionEnd` and `Interrupt` default to one second and take three at most (*documented*: "Config shape"; *source*: `discovery.rs`, `normalize_command_hook`).
- Matching hooks of one event run at once, and Codex waits for all of them unless one is `async` (*documented*: "How hooks run").
- Exit 0 with nothing printed is a success and decides nothing. Exit 2 with a reason on standard error blocks or denies, for the events that can block. Any other status is a failed hook, which Codex reports and goes on (*documented*: "Common output fields"; *source*: `hooks/src/events/permission_request.rs`, `parse_completed`).
- `statusMessage` is shown while the hook runs (*documented*: "Config shape").

### The events

Every payload carries `session_id`, `cwd`, `transcript_path` and `hook_event_name`, and all but `SessionEnd` carry `model`. A hook that fires inside a subagent carries the `session_id` of the session that started it, with `agent_id` and `agent_type` (*documented*: "Common input fields"; *source*: `hooks/schema/generated/*.command.input.schema.json`). `session_id` is the identifier of the thread.

| Event | When (*documented*, unless marked) | The adapter reports |
|---|---|---|
| `SessionStart` | A session starts, resumes, is cleared, compacted or forked; `source` says which | Nothing: a session shows when it starts working, as the maintainer decided for Claude Code |
| `UserPromptSubmit` | A prompt is about to be sent | Working, and the session started if it was unknown. The first line of `prompt` titles the session, and `cwd` gives its repository and branch, read again at the later events of the session; see [../decisions/names.md](../decisions/names.md) |
| `PreToolUse`, `PostToolUse` | Before and after most local tools: `Bash` for shell commands, `apply_patch`, MCP tools as `mcp__server__tool`, and other function tools. Not hosted tools such as web search | Working. `PreToolUse` of `request_user_input` makes the session wait for the user (*supposed*: that tool is a local function tool and does not opt out in `core/src/tools/handlers/request_user_input.rs`) |
| `PermissionRequest` | Codex is about to ask for approval: a command that needs it, a patch, an MCP tool, network access, more permissions. Not for a command that needs none | A permission request. See below |
| `SubagentStart`, `SubagentStop` | A subagent started or stopped inside the session | Working |
| `Stop` | A turn of the session itself ended. A subagent's turn fires `SubagentStop` instead (*source*: `core/src/hook_runtime.rs`, `run_turn_stop_hooks`) | Done |
| `Interrupt` | The user interrupted a turn of the session itself; not for subagents | Done: it is the user's turn |
| `PreModelRequest`, `PostModelRequest` | Before and after each attempt at a model request, retries included. `PostModelRequest` has `status`: `completed`, `failed` or `cancelled`, and `kind`: `sampling`, `foreground_compaction` or `background_compaction` | Working for a sampling attempt of the session itself. A failed attempt can mean a failed turn; see "A failed turn" |
| `PreCompact`, `PostCompact` | Around compaction | Nothing |
| `SessionEnd` | The session ended: Codex closed normally, or the conversation was archived, deleted, or idle for thirty minutes in no client. Not for subagents. `reason` is always `other` | The session closed |

**A failed turn has no event.** A turn that ends on an error sends an error to the interface and ends without running `Stop` (*source*: `core/src/session/turn.rs`, the arm `Err(e)` of the turn loop, which breaks out without `completion_hooks.finish`). Hooks see it only as a `PostModelRequest` with `status: failed`, and that is not proof: Codex retries a failed attempt, each retry with its own `PreModelRequest` and `PostModelRequest` (*source*: `core/src/hook_runtime/sampling.rs`), up to five times with a backoff that starts at 200 milliseconds, and without limit after a lost connection, waiting up to sixty seconds between two tries (*source*: `core/src/responses_retry.rs`, `MAX_CONNECTION_RETRY_DELAY`; `features/src/lib.rs`, `unbounded_connection_retries` on by default). A server may also ask it to wait longer. So the adapter reports a failure only once Codex has not tried again for longer than it waits between tries; see "Provisional decisions" in [README.md](README.md#provisional-decisions).

**What a session identifier means.** Not confirmed by a run. *Supposed* from the documentation: a resumed session keeps its identifier (`source: resume`) and a forked one gets a new one. Whether `/new` or `/clear` in the terminal ends the old session with `SessionEnd` is not said; if it does not, the old session stays in the notch, done, until the user dismisses it.

### A permission can be answered from outside

- A `PermissionRequest` hook answers with `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}`, or `"behavior":"deny"` with a `message`. Any deny among the hooks wins, else an allow lets the call run without a prompt, else Codex asks as usual (*documented*: "PermissionRequest"; *source*: `permission_request.rs`, `resolve_permission_request_decision`).
- **The hook runs before Codex shows its own approval.** Codex asks the user, or its automatic reviewer, only after every `PermissionRequest` hook returned without a decision (*source*: `core/src/tools/approvals.rs`, `request_approval_with_user_prompt`; *documented*: "It can allow the request, deny the request, or decline to decide and let the normal approval prompt continue"). So while the adapter holds the hook open, the terminal shows no approval: the request can be answered in Blossom, or the turn interrupted, and nowhere else. This is the opposite of Claude Code, where both ask at once.
- There is no "always": `updatedPermissions` is "reserved for future behavior and fail[s] closed today" (*documented*), and the source drops the decision of an output that carries it (*source*: `hooks/src/engine/output_parser.rs`, `parse_permission_request`). So the options are Allow and Reject.
- A checkpoint that a managed policy says needs a person ignores an allow from a hook and still asks (*source*: `approvals.rs`, `requires_human_approval`).
- The input of a shell command is `{"command": ..., "description": ...}`, where `description` is the justification the model gave, or `network-access <host>` for network access. The title shows the command and leaves out the justification, which could contradict it, except a description that starts with `network-access `, which comes first: without it a network approval would look like the approval of a command. A patch is `{"command": <the patch>}`. An MCP tool sends its arguments. `write_stdin` and `request_permissions` send objects of their own (*source*: `approvals.rs`, `permission_request_payload`; `core/src/tools/sandboxing.rs`, `PermissionRequestPayload::bash`). There is no `tool_use_id` in this payload (*source*: the input schema).
- Plain text on standard output is ignored, and JSON is read only when the whole output, trimmed, is one object (*documented*; *source*: `output_parser.rs`, `parse_json`). So text that a startup file prints before the decision makes the decision unreadable, and Codex asks as usual.
- What an approval would do is read from that input alone (*source*, at `rust-v0.173.0`: `approvals.rs`, `permission_request_payload`; `apply-patch/src/parser.rs`, the grammar of a patch; `apply-patch/src/lib.rs`, `ApplyPatchAction::patch`, the patch without a wrapper). A shell command and a request for network access carry the `command` as text of kind `execute`. A patch carries one change per hunk of an added or updated file: an added file is its text with no text before it, an updated hunk the lines it keeps and removes before and the lines it keeps and adds after, under the path the patch names. A patch that deletes or moves a file, or any line that does not follow the grammar, carries nothing more than its title: the panel would show a part of the patch as if it were all of it. MCP tools, `write_stdin` and `request_permissions` carry their title alone.
- No `PermissionRequest` fires when the approval policy is `never`, as in `codex exec` by default (*supposed*, from `exec/src/lib.rs` and the documentation that it runs for approvals only).

### What does not work

- Codex gives a hook no way to tell a headless `codex exec` from a session in the terminal: no variable, and no field in the payload. The originator `codex_exec` is set inside the process (*source*: `exec/src/lib.rs`, `set_default_originator`). So a run of `codex exec` shows in the notch while it runs, unlike `claude -p`.
- A hook of the desktop app or the IDE extension runs under their app server, a process that lives as long as the app, not as the session (*supposed*). The adapter's check that the process of a session still exists then never closes the session; `SessionEnd` and the thirty idle minutes still do.
- Transcripts are not a stable interface (*documented*: "Common input fields").

## Shape of the adapter

The same as the Claude Code adapter, [adapter.md](adapter.md), whose security decisions apply unchanged; see [../decisions/socket.md](../decisions/socket.md).

1. The adapter is a process Blossom launches. It listens on `~/Library/Application Support/Blossom/codex/socket`, in a folder of mode `0700`, with a socket of mode `0600`, claimed the same way: a long path refused, a symbolic link removed and never followed, a live socket left to its adapter, a dead one replaced. No port is opened.
2. Every hook is a command hook that posts its payload with `/usr/bin/curl -q --unix-socket`, found through `$HOME`, and names its process in the header `Blossom-Process`: the parent of the hook's shell, which is the Codex process. The hook of `UserPromptSubmit` also runs `terminalCapture` of the SDK and sends what it finds with `terminalHeaders`, see [../decisions/place.md](../decisions/place.md); no other hook pays for the walk of the processes.
3. An observation is answered at once with nothing. The permission hook is held until Blossom answers, sixty seconds at most, and prints what the adapter responds. With Blossom closed, the adapter gone, a timeout or any failure it prints nothing, which Codex reads as no decision. A permission without an answer never becomes allow.
4. The user installs the hooks once, as an entry in `~/.codex/hooks.json`, and trusts them in `/hooks`.

The code the two adapters share, claiming the socket, holding a hook for a decision, escaping a title and asking whether a process exists, lives in the TypeScript SDK, so neither copy can drift from the other.

### Security

The hooks keep every rule of the Claude Code adapter: `/usr/bin/curl -q`, `/usr/bin/true` and full paths, so neither `~/.curlrc` nor a program earlier in the `PATH` nor a shell function can print a decision; a status of 0 whatever happens; nothing printed by an observation. Two things differ.

- **The startup file of the shell.** Codex runs each hook through the user's shell, and that shell reads its startup files, `~/.zshenv` or `$BASH_ENV` among them, before the command. The environment Codex inherited, such as `SHELLOPTS` with `BASH_XTRACEFD`, can make the shell print too. A file that prints text makes every decision unreadable, so Codex asks in the terminal, and makes the `Stop` hook fail, because `Stop` takes JSON or nothing. A file that printed an allow decision, with Blossom closed, would allow. Such a file is code that runs in every shell of the user, so whoever writes it already runs anything; that is the same trust as the rest of the user's configuration, and the hook cannot do better because it starts after the file ran.
- **Exit 2 denies.** A hook that exits with 2 and writes to standard error denies the call or blocks the event. Every command ends with `|| /usr/bin/true`, so it always exits with 0.

## Scope

The adapter in `adapters/codex`, written with the TypeScript SDK; the code it shares with `adapters/claude`, in the SDK; its hooks and their installation in `adapters/codex/README.md`. No protocol change: the messages of [../architecture/protocol.md](../architecture/protocol.md) cover it.

## Out of scope

The app server and `--remote`. Starting or prompting sessions from Blossom. Reading transcripts, except the end of the one the last hook named, for the limits of the plan only, see [limits.md](limits.md). Questions answered from Blossom: `request_user_input` and MCP elicitations stay in Codex. Hooks in `config.toml`, project hooks and plugins: one way to install, as for Claude Code.

## Tasks

### Research

This file. Done when every question of the goal has an answer with its source, or says that it is supposed.

### The adapter

Built in `adapters/codex`, with the commit scope `codex`. Its tests pass. Not run against a real Codex.

- Its manifest names one agent, `codex`, display name Codex, with the logo `codex` of the catalog and the suggested colors of [../design/logos.md](../design/logos.md): background `#f2f2f0`, foreground `#000000`. Until the catalog ships the shape, the tile shows initials, as for every agent.
- It reports sessions and their status as the table above says, closes a session on `SessionEnd` and when its process is gone, and raises a permission request with Allow and Reject.
- Done when the tests cover every row of the table with payloads written from the schemas, every command of its hooks file against a listener and against the curl configuration of the user, and the socket through its listener; and `bun run lint`, `build` and `test` pass.

### Installing the hooks

Documented in `adapters/codex/README.md`, and the commands were run on copies in a scratch folder, never on the user's files: install and then remove gave back the original, compared with `jq -S`, for no file, which comes back as `{}`, an empty object, a file with no hooks, and a file with the user's own hooks, one of them a `curl` to another socket; installing twice and removing once gave back the original; a file of mode `600` kept its mode; a symbolic link stayed a link while its target changed; and a file that is not valid JSON was left untouched, with an empty merged file. Trusting the hooks in `/hooks` was not tried. The steps: a command that writes the merged `hooks.json` to a new file, a review with `diff`, a backup that is never overwritten, and putting the content in place; the same for removing them; trusting them in `/hooks`.

## Not verified

Everything that needs Codex to run. "Checks by hand" in `adapters/codex/README.md` lists each one with its steps, for a Codex that works and has a session. The main ones:

1. That the hooks run at all once trusted, and the payloads are what the schemas say.
2. That the terminal shows the hook's `statusMessage` while Blossom holds a request, and its own approval once the hook gives up after sixty seconds.
3. That interrupting a turn while a request is held ends the hook.
4. Which process is the parent of the hook's shell in the terminal, the desktop app and the IDE extension.
5. Whether `/new` and `/clear` end the old session with `SessionEnd`.
6. That a failed turn ends with a failed `PostModelRequest` and nothing after it.
7. That `PreToolUse` fires for `request_user_input`.
8. That the hook of a prompt finds the terminal device of Codex and the variables of its terminal, within about 50 ms, and that a change of its command asks for a new review in `/hooks`.
9. That the `command` of a patch in `PermissionRequest` is the patch Codex applies, so the changes the request carries are the ones that run.
