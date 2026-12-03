# Phase 16: Cursor CLI adapter

## Goal

The command line agent of Cursor, `cursor-agent`, also started as `agent`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps and how many subagents run. Its approvals are answered where Cursor lets a program outside it answer them.

It takes "bring your own agent" beyond Claude Code, Codex and Gemini CLI. Its decisions are provisional, each the most conservative option found, and are listed in [README.md](README.md) under "Cursor CLI adapter".

## How it was researched

The release read is `cursor-agent` 2026.03.30-a5d3e17, as its installer lays it out in the home folder of a user. It was not run: running it needs a home folder of its own, so that nothing is written to the user's `~/.cursor`, and a session signed in to an account. Every statement below comes from reading:

- the JavaScript bundle of that installed version, searched with `grep` and read around each match, never executed. A statement marked *bundle* names the file of the bundle, such as `357.index.js`, and the function or the object it was read in;
- the documentation of hooks and of the command line agent. Since late 2026 the pages of `cursor.com/docs` redirect to `docs.grok.com/build/...`, and [cursor.com/brand](https://cursor.com/brand) says "Cursor is now Grok Build". The hooks page there describes the hooks of the Grok Build Agents Window, which keep the names, the files and the variables of Cursor. A statement marked *documented* names the page;
- the forum of Cursor, where staff answer questions about the command line agent. A statement marked *forum* links the thread and gives its date.

A statement marked *supposed* is an inference from the others and is not confirmed. Nothing about `cursor-agent` is marked *tested*. What is marked *tested* is the adapter's side alone: the hook commands, run by `zsh` and `bash` the way `cursor-agent` runs them, against the adapter's socket.

The newest release named on the forum is 2026.11.05 ([forum, 10 November 2026](https://forum.cursor.com/t/cursor-cli-2026-11-05-macos-user-level-cursor-hooks-json-is-never-loaded-project-level-cursor-hooks-json-works/177989)). The bundle read here is eight months older. What the hooks send was compared with what the forum says of later versions where it could be; the order of the fields of a payload, which the hooks of the adapter depend on, was not.

## The mechanisms

| Mechanism | What it says | Sessions it sees | Approvals | Verdict |
|---|---|---|---|---|
| Hooks | Twenty events in the bundle, of which the command line agent fires sixteen. Each runs a command and waits for it (*bundle*: `index.js`, the object of hook steps; `357.index.js`, `executeCommandScript`) | Every interactive session in a folder whose hooks file holds them. Headless runs, `agent -p`, do not fire `beforeSubmitPrompt` and `stop` (*forum*, [11 November 2026](https://forum.cursor.com/t/cursor-cli-2026-11-05-macos-user-level-cursor-hooks-json-is-never-loaded-project-level-cursor-hooks-json-works/177989)) | Neither answered nor seen: a hook can only deny, and no hook fires while the agent asks. See below | Chosen |
| Agent Client Protocol, `agent acp` | JSON-RPC over stdio, with the agent as the ACP agent: `session/request_permission` that the client answers, and extensions such as `cursor/ask_question` (*bundle*: `414.index.js`, the surface `acp`) | Only the sessions the client creates and prompts | Seen and answered, by the client that started the session | Not the user's sessions |
| Headless output, `--output-format stream-json` | JSON lines of one run; the bundle refuses the option without `--print` (*bundle*: `index.js`) | Only the run the reading program started | None | Not the user's sessions |
| Transcripts | `transcript_path` names a JSON lines file per conversation (*bundle*: `357.index.js`, `getTranscriptPathIfExists`) | Every session | None | Its lines are the conversation itself. Reading them would read every prompt |

MCP is the other direction: a server the agent calls when the model wants a tool.

## The Agent Client Protocol

`agent acp` is real (*bundle*: `414.index.js`). As with Gemini CLI, ACP is a protocol between an editor and an agent the editor launches: the program on the other end creates the session and types the prompts. A session the user starts by typing `agent` in a terminal is another process that speaks no ACP, and nothing in `agent acp` lets a client see it. So ACP gives Blossom no more direct way to see the user's sessions. A proxy that an ACP editor launches in place of `agent acp`, as [gemini.md](gemini.md) describes, would see and answer the approvals of the sessions in that editor, and none of the terminal. It is not built.

## Cursor hooks

### Where hooks come from

- A hooks file is `{"version": 1, "hooks": {"<event>": [{"command": "..."}]}}`. An entry may also carry `timeout` in seconds, `matcher`, `failClosed`, `loop_limit` and `type` (*documented*: [hooks](https://docs.grok.com/build/agents-window/hooks)). The file is read as JSON with comments (*bundle*: `357.index.js`, `parseJSONC`).
- The command line agent reads the enterprise file, `/Library/Application Support/Cursor/hooks.json` on macOS, the hooks of a team from its dashboard, the user's `~/.cursor/hooks.json` and the project's `.cursor/hooks.json`. It also reads the hooks of Claude Code: `~/.claude/settings.json`, and the project's `.claude/settings.json` and `.claude/settings.local.json` (*bundle*: `357.index.js`, the loader of hook files).
- The project file is read only at the root of the workspace (*forum*, [11 November 2026](https://forum.cursor.com/t/cursor-cli-2026-11-05-macos-user-level-cursor-hooks-json-is-never-loaded-project-level-cursor-hooks-json-works/177989)). No variable or option names another hooks file (*bundle*: no such name found). So the one place a session can try hooks without touching the user's own files is the `.cursor/hooks.json` of a folder made for it.
- A user reported on 10 November 2026 that version 2026.11.05 on macOS never loads `~/.cursor/hooks.json` while the project file works. The reply says that the command line agent reads it the same way as the project file and asks for a diagnosis; the thread does not say how it ended (*forum*, same thread).
- No step asks the user to trust project hooks: the loader always reads them (*bundle*: `357.index.js`, the call `load()` with no option). The documentation says the same: hooks "run without a separate trust step" (*documented*).
- The hooks of every source that match an event all run, side by side, and their answers are merged: a deny wins over an ask, which wins over an allow (*bundle*: `357.index.js`, `executeAllAndMerge`).

### How a command hook runs

- The command line agent appends the payload to the command as a here document, `<command> <<'CURSOR_HOOK_EOF'`, then the payload on one line, then `CURSOR_HOOK_EOF`, and runs that text through its own shell executor, outside any sandbox (*bundle*: `357.index.js`, `executeCommandScript`). The payload is `JSON.stringify` of an object, so it holds no line break of its own.
- The executor is the user's shell, `zsh` or `bash`, which it starts once as an interactive login shell to capture its state: functions, aliases, options. Each command then runs in a new `zsh -c` or `bash -c` that restores that state and evaluates the command with `eval` (*bundle*: `index.js`, the module `shell-exec`, `rt` and the class `Ge`). For `zsh` it turns `nounset` off after restoring the state; for `bash` that was not read. So the hook runs with the user's functions and aliases, and may run with `set -u`.
- The environment adds `CURSOR_PROJECT_DIR`, `CURSOR_VERSION`, `CURSOR_USER_EMAIL`, `CURSOR_TRANSCRIPT_PATH` and `CLAUDE_PROJECT_DIR` (*bundle*: `357.index.js`, `buildHookEnvironment`). No variable names the conversation or the process.
- The timeout is sixty seconds unless the entry gives one (*bundle*: `index.js`, the default of the module `hooks`).
- **What a hook prints decides.** An exit status of 2 blocks: the tool is denied, a prompt is not sent. Any other status that is not zero, a timeout, empty standard output and output that is not JSON are ignored, unless the entry sets `failClosed` (*bundle*: `357.index.js`, `executeCommandHook`). Standard error is read only with the status 2. The documentation says that JSON it cannot read blocks a permission hook even without `failClosed` (*documented*); the bundle does not. A hook that should decide nothing prints nothing and exits with 0 either way.
- `stop` and `beforeSubmitPrompt` run only when the user's or the project's hooks file holds that event (*bundle*: `434.index.js`, the checks before both calls).

### The events

Every payload carries `conversation_id`, `generation_id` and `model` first, then the fields of its event; the executor then adds `session_id`, the same as `conversation_id`, `hook_event_name`, `cursor_version`, `workspace_roots`, a list with the one folder of the workspace, `user_email` and `transcript_path`, in that order, at the end (*bundle*: `357.index.js`, `executeHookForStep`; the calls listed below).

| Event | Fired by the command line agent | Its fields | The adapter reports |
|---|---|---|---|
| `sessionStart` | When a chat starts, not when one is resumed (*bundle*: `434.index.js`) | `is_background_agent`, `composer_mode` | Nothing: a session shows when it starts working, as decided for Claude Code |
| `beforeSubmitPrompt` | Before each prompt of an interactive session (*bundle*: `434.index.js`); not headless (*forum*) | `prompt`, `attachments` | Working, and the session started if it was unknown |
| `preToolUse` | Before each tool, local or run by the server, MCP tools as `MCP:<name>` (*bundle*: `357.index.js`, `index.js`) | `tool_name`, `tool_input`, `tool_use_id`, `cwd` | Working; the tool in use; a step |
| `postToolUse`, `postToolUseFailure` | After a tool that ran, or failed or was denied (*bundle*: the same files) | `tool_name`, `tool_input`, `tool_output` or `error_message`, `failure_type`, `is_interrupt` | The step ends |
| `stop` | The end of a turn; `status` is `completed`, `aborted` or `error` (*bundle*: `434.index.js`) | `status`, `loop_count`, counts of tokens | Done, or failed for `error` |
| `sessionEnd` | The chat ends; `reason` is `completed`, `aborted` or `error` (*bundle*: `434.index.js`) | `reason`, `duration_ms` | The session closed |
| `beforeShellExecution`, `afterShellExecution`, `beforeMCPExecution`, `afterMCPExecution`, `beforeReadFile`, `afterFileEdit` | Around those tools (*bundle*: `357.index.js`) | The command, its output, the path, the edits | Not installed: `preToolUse` and `postToolUse` cover every tool |
| `subagentStart`, `subagentStop` | Sent by the server when a subagent starts and stops (*bundle*: `index.js`) | `subagent_id`, `subagent_type`, `task`, `parent_conversation_id` | Not installed, see "Subagents" |
| `preCompact` | Before the history is compacted | | Not installed |
| `afterAgentResponse`, `afterAgentThought`, `beforeTabFileRead`, `afterTabFileEdit` | Never: named in the bundle and never called (*bundle*); `afterAgentResponse` is still missing in the command line agent on 12 April 2026 (*forum*, [thread](https://forum.cursor.com/t/cursor-cli-doesnt-send-all-events-defined-in-hooks/148316)) | | |

**A question has no hook.** The command line agent has a tool that asks the user to pick among options (*bundle*: `434.index.js`, `askQuestionPrompt`), and it fires neither `preToolUse` nor `postToolUse`; staff confirmed it on 29 May 2026 and the thread is still open on 7 October (*forum*, [thread](https://forum.cursor.com/t/cursor-cli-askquestion-tool-skips-pretooluse-and-posttooluse-hooks/161836)). So Blossom neither sees nor answers a question of Cursor.

**Subagents.** The `Task` tool starts a subagent; `preToolUse` names it `Task` (*documented*: the matcher of `preToolUse`). The server's `subagentStart` and `subagentStop` carry `conversation_id` and `parent_conversation_id` side by side, and which of the two is the session the user typed in was not settled by reading. A subagent has a transcript of its own (*bundle*: `357.index.js`, `getSubagentTranscriptPathIfExists`), so its tools may report under a conversation of their own (*supposed*).

### An approval can be neither answered nor seen

- The bundle checks the answer of `beforeShellExecution`, `beforeMCPExecution`, `beforeReadFile` and `preToolUse` for one thing: `permission` equal to `deny` (*bundle*: `357.index.js`, every call above). `allow` and `ask` change nothing, and the normal approval of the agent runs after the hook as if it had said nothing (*bundle*: `index.js`, `pendingDecisionStore.requestApproval` is called by the inner executor, after the hooks). Staff said on 21 March 2026 that "Only `deny` works" ([forum](https://forum.cursor.com/t/beforeshellexecution-returns-permission-ask-but-sandboxed-agent-shell-still-runs-the-command-sandbox-true/155438)), and users reported that `allow` does not skip the prompt in late 2025 ([forum](https://forum.cursor.com/t/hooks-beforeshellexecution-allow-ask-ignored/144244)).
- No event fires while the agent waits for the user to approve. The bundle has no `notification` event.
- So Blossom cannot answer an approval of Cursor, and cannot tell that one is waiting: a session that waits for an approval shows working in the notch, with the tool it asked about as the tool in use. Holding a hook to ask Blossom would only let Blossom deny, before the agent knows whether it would ask at all, for every tool.

### The hooks of Claude Code run too

`cursor-agent` runs the hooks of the user's `~/.claude/settings.json` on its own events, with the name of its own event, such as `preToolUse`, in `hook_event_name`, and payloads of its own shape (*bundle*: `index.js`, the map from the events of Claude Code to its own; *forum*, [28 September 2026](https://forum.cursor.com/t/cursor-agent-imported-claude-code-plugin-hooks-get-a-cursor-shaped-payload-so-pretooluse-gates-fail-open/173171)). `Notification` and `PermissionRequest` are not mapped. So a user who installed the hooks of the Claude Code adapter sends the events of Cursor to the socket of the Claude Code adapter as well. That adapter knows none of these event names and starts and changes nothing from them (*tested* with payloads of this shape in `adapters/claude/tests/tracker.ts`), and neither keeps nor logs what they carry (*read* in its listener and tracker). A hook that is in a Cursor file with the same command is not run twice.

## Shape of the adapter

1. The adapter is a process Blossom launches. It listens on `~/Library/Application Support/Blossom/cursor/socket`, claimed with the code of the SDK and the rules of [../decisions/socket.md](../decisions/socket.md).
2. Six command hooks: `beforeSubmitPrompt`, `preToolUse`, `postToolUse`, `postToolUseFailure`, `stop` and `sessionEnd`.
3. A hook passes on nothing of the payload but what the adapter needs, read with one `sed` expression per event and the C locale: the identifier of the session, the name of its own event, the name of the tool, the status of `stop`, and for `beforeSubmitPrompt` the folder of the workspace. The expression is anchored at both ends of the payload: the fields `cursor-agent` puts first, and the fields its executor puts last. A string of JSON cannot hold an unescaped quote, so no prompt, input or output can be taken for one of those fields. Every value but the folder must be letters, digits and a few signs, 64 characters at most; the folder is passed on as the JSON string it was. A payload that does not match, because it is longer than 1 MiB or because a later version reorders its fields, sends nothing. `workspace_roots` may be empty, `null` or hold several folders, and `model`, `user_email` and `transcript_path` may be `null` or missing; only `beforeSubmitPrompt` with exactly one folder sends a folder.
4. The hook builds its own body from those fields and posts it with `/usr/bin/curl -q`, everything it runs writes to `/dev/null`, and it ends with `|| /usr/bin/true`. That holds against the configuration of `curl` and whatever answers on the socket, not against the user's own shell state, which `cursor-agent` restores first: a function named with a full path, an exit trap or an alias can still make the hook print or exit with 2.
5. Every hook names its process in the header `Blossom-Process: ${PPID-}`. The shell that evaluates the command is started by `cursor-agent` itself (*bundle*: `index.js`, the class `Ge` spawns it), so `PPID` is that process (*supposed*: the spawn was read, not run). The adapter watches a process once two events in a row name it, and closes a session whose watched process is gone, every five seconds.
6. The payload is passed to the shell among its arguments (*bundle*: the class `Ge` passes the command as `$1`), so an event larger than what macOS allows the arguments and the environment of a process, about a mebibyte, runs no hook (*supposed*).
7. The adapter never sends `session/request_permission` or `elicitation/create`.
8. The hook of `beforeSubmitPrompt`, once its payload matched, also runs `terminalCapture` of the SDK before `printf` and `curl`, and sends what it finds with `terminalHeaders`; see [../decisions/place.md](../decisions/place.md). It names every variable with a default, so the `nounset` a user's state may restore does not stop it, and calls `/bin/ps` and `/usr/bin/false` by their full paths, so a function of the user named `ps` changes nothing. `cursor-agent` runs hooks outside any sandbox (*bundle*), so the walk of the processes is not refused; that the environment of the hook still holds the variables of the terminal `cursor-agent` runs in is *supposed*: the bundle adds variables to it and was not seen to remove any.

## Scope

The adapter in `adapters/cursor`, written with the TypeScript SDK; its hooks and how to install them in `adapters/cursor/README.md`. No protocol change.

## Out of scope

Answering an approval or a question from Blossom, which Cursor does not allow from outside. Seeing that an approval waits, which no hook says. The ACP proxy. Reading transcripts. Headless runs, which fire neither `beforeSubmitPrompt` nor `stop`.

## Tasks

### The adapter

Built in `adapters/cursor`, with the commit scope `cursor`; its first commits used `adapter`.

| Event | The adapter sends |
|---|---|
| `beforeSubmitPrompt` of a session it does not know | `session/started`, then the repository of the folder as the project and its branch as the title, or outside a repository the name of the folder as the title; the hooks pass on no prompt. The branch is read again at the later events of the session. A started session is working; see [../decisions/names.md](../decisions/names.md) |
| `beforeSubmitPrompt` | `working`; after a turn that ended, the steps start again |
| `preToolUse` | `working`, the tool as the activity and as a step in progress; after a turn that ended, the steps start again; `Task` counts a running subagent |
| `postToolUse`, `postToolUseFailure` | The oldest running step of that tool completed or failed; the activity withdrawn when no step runs; `Task` stops counting. After the turn ended, the status stays |
| `stop` | `completed` for `completed` and `aborted`, `failed` for `error`; the steps still running fail and the subagents stop counting |
| `sessionEnd` | `session/closed`; nothing for a session it does not know |
| Any event but `beforeSubmitPrompt` of a session it does not know | Nothing |
| No event: the process that last reported for a session no longer exists | `session/closed`, asked every five seconds |
| `beforeSubmitPrompt` of a sixty-fifth session | `session/closed` for the session heard from least recently, then the new one: the host stops an adapter that lists more than 128 |

- Done when the tests cover every row with payloads written from the bundle, every command of the hooks file run by `zsh` and `bash` against a listener, with nothing listening, with a hostile configuration of `curl`, with functions that shadow the programs it runs, with `set -u`, with a payload of several megabytes and with payloads whose fields try to pass for another; and `bun run lint`, `build` and `test` pass.

### Installing the hooks

Documented in `adapters/cursor/README.md`: trying them in a folder made for it, installing them in `~/.cursor/hooks.json` with a `jq` command that writes a new file to review and a backup that is never overwritten, and removing them by the socket their command names.

## Not verified

Each of these needs `cursor-agent` signed in. The checks are under "Checks by hand" in [`adapters/cursor/README.md`](../../adapters/cursor/README.md).

1. That the payloads of a current release keep the order of fields read in 2026.03.30: `conversation_id`, `generation_id` and `model` first; `session_id`, `hook_event_name`, `cursor_version`, `workspace_roots`, `user_email` and `transcript_path` last.
2. That `PPID` of a hook is the `cursor-agent` process of the session, the same for the whole session.
3. Whether the tools of a subagent report under the conversation of the session or one of their own.
4. That `~/.cursor/hooks.json` is read on macOS by the release the user runs.
5. That an approval leaves the session working with the tool it asks about, and that a denied one ends with `postToolUseFailure`.
