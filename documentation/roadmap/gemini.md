# Phase 14: Gemini CLI adapter

## Goal

Gemini CLI, the coding agent of Google, shows up in the notch next to Claude Code: its sessions with their status, and the moments it waits for the user to confirm a tool.

The maintainer asked for an adapter for Gemini CLI. Its provisional decisions are listed in [README.md](README.md#provisional-decisions) under "Provisional decisions".

## How it was researched

Not run against a real Gemini CLI. Every statement about Gemini CLI below comes from reading:

- the source of Gemini CLI at the tag `v0.71.1`, the latest release on 1 December 2026 (published 24 November), downloaded from `github.com/google-gemini/gemini-cli` with `curl` into a scratch folder;
- the documentation in `docs/` at the same tag, which is what the documentation site publishes.

A statement marked *source* was read in the code of `v0.71.1`, with the file named from `packages/` and the line where it helps. One marked *documented* comes from `docs/` at that tag, with the page named. One marked *supposed* is an inference from either and is not confirmed. Nothing about Gemini CLI is marked *tested*. What is marked *tested* is the adapter's side alone: the hook commands, run by `bash` the way Gemini CLI starts them, against the adapter's socket. The payloads in the adapter's tests are written from the input types in `core/src/hooks/types.ts` and the integration tests in `integration-tests/hooks-system.test.ts`, and say so; none was captured from a run.

## The mechanisms

Gemini CLI has seven ways for another program to learn what it does. Only one reaches the sessions the user starts by hand in a terminal.

| Mechanism | What it says | Sessions it sees | Confirmations | Verdict |
|---|---|---|---|---|
| Hooks | Eleven lifecycle events. Each runs a command, and Gemini CLI waits for it (*documented*: `hooks/index.md`) | Every session whose settings hold the hooks, in a trusted folder: the terminal, `gemini -p`, and `--acp` (*source*: `core/src/hooks/hookRegistry.ts`, `processHooksFromConfig`) | Seen: the `Notification` event `ToolPermission` fires before the dialog. Not answered: no hook decision can approve a call, see below | Chosen |
| Agent Client Protocol, `gemini --acp` | JSON-RPC over stdio, with Gemini CLI as the agent: `session/update`, `session/request_permission` that the client answers (*source*: `cli/src/acp/acpSession.ts`) | Only the sessions the client creates with `session/new` or `session/load` and prompts itself (*source*: `cli/src/acp/acpRpcDispatcher.ts`) | Seen and answered, by the client that started the session | Not the user's sessions; see "The Agent Client Protocol" |
| Headless output, `gemini -p --output-format stream-json` | JSON lines: `init`, `message`, `tool_use`, `tool_result`, `error`, `result` (*documented*: `cli/headless.md`) | Only the run the reading program started | None | Not the user's sessions |
| Local telemetry, `GEMINI_TELEMETRY_OUTFILE` | OpenTelemetry records written to a file, hook calls and tool decisions among them (*documented*: `cli/telemetry.md`) | Those started with that setting | Recorded after the user decided | Late, batched, and only for sessions started with it. The other target is an OTLP collector on a network port |
| IDE companion | Gemini CLI connects to an MCP server the editor runs on `127.0.0.1`, found through a file in the temporary folder, and lets the editor accept or reject the diff of an edit (*source*: `core/src/ide/ide-connection-utils.ts`, `core/src/scheduler/confirmation.ts`, `waitForConfirmation`) | The session that found that editor | Edits only, answered by whoever plays the editor | Needs a network port and pretending to be an editor |
| A2A server, `packages/a2a-server` | Gemini CLI as a remote agent over HTTP | The tasks sent to it | Answered by its client | Its own sessions, on a network port |
| The SDK, `packages/sdk` | A program drives Gemini CLI | The sessions it starts | Its own | Not the user's sessions |

MCP is the other direction: a server Gemini CLI calls when the model wants a tool. It learns nothing of the session's life.

So the adapter does what the Claude Code adapter does: Gemini CLI runs a command hook on each event, the hook posts the event to a socket in the user's folder, and the adapter, which Blossom launches and which lives as long as Blossom, listens there.

## The Agent Client Protocol

Blossom's protocol follows ACP where both overlap, so `gemini --acp` was looked at first. It is real and current:

- `--acp` starts the mode, and `--experimental-acp` is kept as its old name (*source*: `cli/src/config/config.ts`, lines 373 and 377). It speaks ACP through `@agentclientprotocol/sdk` 0.16.1 (*source*: `cli/package.json`).
- It implements `initialize`, `authenticate`, `session/new`, `session/load`, `session/prompt`, `session/cancel` and `session/set_mode`, and sends `session/update` with message chunks, tool calls and their updates (*source*: `cli/src/acp/acpRpcDispatcher.ts`, `cli/src/acp/acpSession.ts`; *documented*: `cli/acp-mode.md`).
- A tool that needs confirmation becomes `session/request_permission` to the client, and the client's answer is the decision (*source*: `acpSession.ts`, lines 819 and 1169).

ACP is a protocol between an editor and an agent the editor launches. Gemini CLI is the agent, and the program on the other end is the client that creates the session and types the prompts. A session the user starts by typing `gemini` in a terminal is a different process that speaks no ACP, and nothing in `--acp` lets a client see it. For Blossom to use it, Blossom would have to be the place where the user talks to Gemini, which it is not: it observes agents, and starting or prompting sessions is out of scope since [adapter.md](adapter.md).

What ACP could give later, and is not built: a proxy that an editor such as Zed launches in place of `gemini --acp`. It would start `gemini --acp` itself, pass every message through unchanged, and report the sessions and permission requests it sees to Blossom, which could then answer a request from the notch, the first answer winning. That covers the sessions of an ACP editor and none of the terminal. It is noted under "Not built" below.

## Gemini CLI hooks

The design echoes Claude Code's: `session_id`, `hook_event_name`, `tool_name`, `tool_input`, a JSON decision on standard output. Gemini CLI even exports `CLAUDE_PROJECT_DIR` to its hooks "for compatibility" (*source*: `core/src/hooks/hookRunner.ts`). The events and what a hook may decide are its own.

### Where hooks come from, and trust

- Hooks live under `hooks` in a settings file: the project's `.gemini/settings.json`, the user's `~/.gemini/settings.json`, the system's `/Library/Application Support/GeminiCli/settings.json` on macOS, and the system defaults next to it, plus extensions (*documented*: `hooks/index.md`; *source*: `cli/src/config/settings.ts`, `getSystemSettingsPath`, `getSystemDefaultsPath`).
- The lists of an event are concatenated across those files, not replaced (*source*: `cli/src/config/settingsSchema.ts`, `mergeStrategy: MergeStrategy.CONCAT` on every event of `hooks`). So hooks added to the user's file run next to the user's own, and a second file can add hooks without touching the first.
- `GEMINI_CLI_SYSTEM_DEFAULTS_PATH` names another file for the system defaults, the layer with the lowest precedence (*source*: `settings.ts`, line 122; `mergeSettings`). That is how one session can try the hooks without installing them: the settings of the user stay as they are.
- Hooks are on by default: `hooksConfig.enabled` defaults to `true` (*source*: `settingsSchema.ts`, `hooksConfig`).
- **No hook of a settings file runs in a folder Gemini CLI does not trust.** The hooks of every settings file, the user's included, are registered only when the folder is trusted (*source*: `core/src/hooks/hookRegistry.ts`, `processHooksFromConfig`, line 180). The hooks of extensions are registered outside that check and run there too (*source*: the same function, lines 188 to 196). Folder trust is on by default (*source*: `settingsSchema.ts`, `security.folderTrust.enabled`), and a folder is trusted once the user says so in the trust dialog or in `trustedFolders.json` (*source*: `core/src/utils/trust.ts`).
- Gemini CLI warns once about project hooks it has not seen, and runs them (*source*: `hookRegistry.ts`, `checkProjectHooksTrust`). It does not warn about hooks in the user's file.
- Two hooks with the same `name` and `command` run once (*source*: `core/src/hooks/hookPlanner.ts`, `deduplicateHooks`; `types.ts`, `getHookKey`). A hook can be turned off by its name with `/hooks disable <name>` or `hooksConfig.disabled` (*documented*: `hooks/index.md`).

### How a command hook runs

- Gemini CLI starts `bash -c <command>` on macOS and Linux. `bash` is looked up in the `PATH` (*source*: `core/src/utils/shell-utils.ts`, `getShellConfiguration`, line 998; `hookRunner.ts`, line 358).
- Before that it replaces `$GEMINI_PROJECT_DIR`, `$GEMINI_CWD`, `$GEMINI_PLANS_DIR`, `$GEMINI_SESSION_ID` and `$CLAUDE_PROJECT_DIR` in the text of the command with quoted values (*source*: `hookRunner.ts`, `expandCommand`).
- The environment is Gemini CLI's, sanitized: with redaction on, or on GitHub, variables whose names look like secrets are dropped, and `HOME`, `PATH`, `SHELL` and a few others always stay. With redaction off, the default, it is passed whole (*source*: `core/src/services/environmentSanitization.ts`). Gemini CLI adds `GEMINI_PROJECT_DIR`, `GEMINI_PLANS_DIR`, `GEMINI_CWD`, `GEMINI_SESSION_ID` and `CLAUDE_PROJECT_DIR`. There is no variable with its process identifier.
- The command runs in the folder of the session with the payload on standard input. On the timeout, 60 seconds by default and given in milliseconds, it gets `SIGTERM`, and `SIGKILL` five seconds later (*source*: `hookRunner.ts`, `executeCommandHook`).
- `bash -c` reads the file named in `BASH_ENV` before the command, and imports exported functions (*supposed*, from how `bash` starts). Whoever sets the environment of Gemini CLI can run anything in a hook anyway; the adapter's commands name every program by its full path, so a function named `curl` or `true` changes nothing.
- **What a hook prints is read from both streams.** Gemini CLI takes standard output, or standard error when standard output is empty, and parses it as JSON. Text that is not JSON becomes `{ decision: "allow", systemMessage: <text> }` with exit status 0 or 1, and `{ decision: "deny", reason: <text> }` with any other (*source*: `hookRunner.ts`, line 455, and `convertPlainTextToHookOutput`). So a hook that should decide nothing must print nothing on either stream.
- Exit status 2 blocks: the tool, the turn or the response, depending on the event (*documented*: `hooks/reference.md`).
- While a hook runs, the terminal shows its name, for three seconds at least (*source*: `cli/src/ui/hooks/useHookDisplayState.ts`; `cli/src/ui/constants.ts`, `WARNING_PROMPT_DURATION_MS`), unless `hooksConfig.notifications` is off.
- `SessionEnd` and `PreCompress` are best effort: Gemini CLI does not wait for them (*documented*: `hooks/reference.md`). It does await `SessionEnd` when it exits (*source*: `cli/src/ui/AppContainer.tsx`, line 651), so the hook is expected to arrive; that is not verified.

### The events

Every payload carries `session_id`, `transcript_path`, `cwd`, `hook_event_name` and `timestamp` (*source*: `core/src/hooks/hookEventHandler.ts`, `createBaseInput`). Nothing names the process, a subagent or whether the session is interactive.

| Event | When | The adapter reports |
|---|---|---|
| `SessionStart` | The session starts, resumes or is cleared; `source` says which (*documented*) | Nothing: a session shows when it starts working, as the maintainer decided for Claude Code |
| `BeforeAgent` | The user submitted a prompt. Once per prompt, also when the turn calls tools and goes back to the model (*source*: `core/src/core/client.ts`, `fireBeforeAgentHookSafe`, `hasFiredBeforeAgent`) | Working, and the session started if it was unknown |
| `BeforeTool` | Before a tool call is checked against the policy, so before any confirmation, for every tool, those of subagents included (*source*: `core/src/scheduler/scheduler.ts`, `_processToolCall`, line 673; `core/src/agents/local-executor.ts` runs its tools through the same scheduler) | Working |
| `Notification`, `notification_type` `ToolPermission` | A tool call needs the user's confirmation. It fires, and Gemini CLI waits for its hooks, before the dialog appears (*source*: `core/src/scheduler/confirmation.ts`, lines 156 and 165). `details` carries the kind, `exec`, `edit`, `mcp` or `info`, the title and, for a command, the command (*source*: `integration-tests/hooks-system.test.ts`) | Waiting for the user. See "A confirmation can be shown, not answered" |
| `AfterTool` | A tool ran, also when it returned an error (*source*: `core/src/core/coreToolHookTriggers.ts`, `executeToolWithHooks`) | Working. It also ends a wait: a tool that ran was answered |
| `AfterAgent` | The turn of the prompt ended: the model gave its final answer and no tool call is pending (*source*: `client.ts`, `fireAfterAgentHookSafe`). Subagents run on a chat of their own and never fire it (*source*: `local-executor.ts`, line 1121) | Done |
| `BeforeModel`, `AfterModel`, `BeforeToolSelection` | Around each request to the model; `AfterModel` once per streamed chunk (*documented*) | Not installed: a process per chunk is too high a price, and the events above say what Blossom shows |
| `PreCompress` | Before the history is compressed (*documented*) | Not installed |
| `SessionEnd` | The CLI exits, or `/clear` ends the session; `reason` says which (*documented*; *source*: `cli/src/ui/commands/clearCommand.ts`) | The session closed |

**A failed turn looks done.** When the request to the model fails, the turn ends without a pending tool call and `AfterAgent` fires as for a turn that worked, with `[no response text]` or whatever the model streamed before the error as its response (*source*: `client.ts`, `processTurn`, the `isError` return at line 901, then `sendMessageStream`, line 1019). No other hook marks the failure. Only `AfterModel` would tell it apart, by its absence, and it runs once per streamed chunk. So the adapter reports done; see "Provisional decisions" in [README.md](README.md#provisional-decisions).

**An interrupted turn says nothing.** When the user presses `esc`, the turn swallows the abort and yields `UserCancelled` (*source*: `core/src/core/turn.ts`, lines 295 and 423), and the interface stops reading the stream there (*source*: `cli/src/ui/hooks/useGeminiStream.ts`, line 1716), which ends the generator before `sendMessageStream` reaches `AfterAgent`. The session stays working in Blossom until its next prompt or until it closes.

**A confirmation denied in the terminal says nothing either.** When every tool of a batch was cancelled, the interface does not send the results back to the model, so neither `AfterTool` nor `AfterAgent` fires (*source*: `cli/src/ui/hooks/useGeminiStream.ts`, `allToolsCancelled`, line 2313). The session keeps waiting in Blossom until its next prompt. It is the user's turn then, so "needs you" is true, if not exact.

**What a session identifier means.** `/clear`, and its other name `/new`, fire `SessionEnd` with reason `clear`, give the session a new identifier, and fire `SessionStart` with source `clear` (*source*: `clearCommand.ts`). So the old session closes and the new one appears with its next prompt. A session resumed with `--resume` keeps the identifier it was saved with (*source*: `cli/src/gemini.tsx`, `resolveSessionId`), and appears with its next prompt. `/resume` inside a running session switches to the identifier of the one it loads and fires no `SessionEnd` for the old one (*source*: `cli/src/ui/hooks/useSessionBrowser.ts`, `config.setSessionId`), so the old one stays in Blossom until Gemini CLI exits or the user dismisses it. Choosing to keep the fallback model after a quota error gives the session a new identifier the same way (*source*: `core/src/fallback/handler.ts`, `rotateSessionId`). Closing the other sessions of the same process at the next event was discarded: in ACP mode one process holds several sessions at once (*source*: `cli/src/acp/acpSessionManager.ts`).

**Two processes.** The `gemini` the user starts starts a second Node.js process, which runs the session, unless `GEMINI_CLI_NO_RELAUNCH` or `SANDBOX` is set (*source*: `cli/index.ts`, line 60). The hooks run in that second process, so it is the parent of their shell. With `--sandbox` Gemini CLI runs inside `sandbox-exec` or a container (*source*: `cli/src/utils/sandbox.ts`); whether its hooks can reach a socket in the user's folder from there was not looked at.

**Calls side by side.** The calls of one batch are checked side by side (*source*: `core/src/scheduler/scheduler.ts`, the `Promise.all` of the validation), and subagents run their own calls. So the `BeforeTool` of one call can come after the `Notification` of another, and the `AfterTool` of one while the dialog of another is open. Nothing in the payload of `Notification` names the call it is about beyond its title and command.

**Subagents.** A subagent has no session of its own and no identifier in the payload: its tool calls fire `BeforeTool` and `AfterTool` with the `session_id` of the session that started it (*supposed*: the hook system belongs to the configuration the subagent shares), and its confirmations fire `Notification`. So a subagent's work shows as its session working, which is what the maintainer decided for Claude Code. How many run cannot be counted.

### A confirmation can be shown, not answered

The order in which a tool call goes is fixed in `_processToolCall` of `core/src/scheduler/scheduler.ts` (*source*):

1. `BeforeTool` runs. Its hook may stop the agent, block the call, rewrite the arguments, or ask for a confirmation the policy would not ask for: `decision: "ask"` (*source*: `core/src/scheduler/hook-utils.ts`, `evaluateBeforeToolHook`).
2. The policy engine decides: allow, deny or ask the user (*source*: `scheduler.ts`, `checkPolicy`, line 704). A safety checker may lower allow to ask or deny, never raise it (*source*: `core/src/policy/policy-engine.ts`, lines 1090 and 1098).
3. Only when the answer is ask, `Notification` fires and then the dialog waits for the user, in the terminal or, in IDE mode, in the editor's diff (*source*: `confirmation.ts`, `resolveConfirmation`).

So:

- **No hook can approve.** `decision: "allow"` from `BeforeTool` is not read: the hook's result carries only `ask` or `block` on to the policy (*source*: `hook-utils.ts`, `HookEvaluationResult`). The policy runs after it either way.
- **A hook can only refuse, and too early.** `BeforeTool` could deny, but it runs before the policy, for every call, and does not know whether the user would be asked. Holding it to ask Blossom would ask for every read of a file and still leave the dialog of the terminal after an allow.
- **The `Notification` hook decides nothing.** Its output is ignored, apart from a `systemMessage` (*documented*: `hooks/reference.md`, "Observability Only").
- **Nothing tells which way the user answered.** An approved call runs and fires `AfterTool`. A denied one fires nothing, see above.

That is why a confirmation of Gemini CLI shows in Blossom as a session that waits for the user, amber, with no request panel and nothing to answer there: Blossom says that Gemini CLI needs you, and you answer in Gemini CLI. In ACP mode the client answers, which is the one place where a confirmation can be answered from outside.

### Headless runs

`gemini -p` runs the same hooks (*source*: `cli/src/gemini.tsx`, line 983, fires `SessionStart` on the non-interactive path). Nothing in the payload or the environment of a hook says that a run is headless, so the adapter cannot hide it as the Claude Code adapter hides `claude -p`. A headless run shows in the notch while it runs.

## Shape of the adapter

1. The adapter is the long-lived process Blossom launches, like any other. It listens on a Unix socket in a folder of the user that nobody else can open: `~/Library/Application Support/Blossom/gemini/socket`. The code that claims the folder and the socket is the one the Claude Code adapter uses, shared through the SDK; see [../decisions/socket.md](../decisions/socket.md).
2. Gemini CLI sends each event to that socket with a command hook that runs `/usr/bin/curl -q --unix-socket`. Gemini CLI waits for the hook, so within one call an event cannot arrive after a later one, and the adapter answers at once with an empty response. Calls that run side by side can interleave, see above.
3. A hook sends only what the adapter needs: the identifier of the session, which Gemini CLI gives it in `GEMINI_SESSION_ID`, and the name of its own event; the hook of `BeforeAgent` adds the folder of the session from `GEMINI_CWD`, only when it is an absolute path of letters, digits, spaces and `+,./@_~-`, 256 characters at most, so it can neither break the JSON nor run anything. It never passes on the payload, which holds prompts, file contents and command output, so a session is titled with its branch or its folder, never its prompt; see [../decisions/names.md](../decisions/names.md).
4. Every hook prints nothing on either stream and exits with 0: the whole command writes to `/dev/null`. Gemini CLI reads text on standard error too, and a hook here never has anything to decide.
5. Every hook names the process of Gemini CLI in a header, `Blossom-Process: $PPID`. `bash` sets `PPID` itself, to the process that started it, which is the Gemini CLI process that runs the session. The adapter asks every five seconds whether that process still exists and closes the sessions whose process is gone, as the Claude Code adapter does.
6. The adapter translates events into protocol messages: `session/started`, `session/update` and `session/closed`. It never sends `session/request_permission`.
7. The user installs the hooks once, as an entry in `~/.gemini/settings.json`, or tries them in one session with `GEMINI_CLI_SYSTEM_DEFAULTS_PATH`.

## Scope

One adapter, in `adapters/gemini`, written with the TypeScript SDK. No protocol change: the messages it needs exist.

## Out of scope

Answering a confirmation from Blossom, which Gemini CLI does not allow from outside. Starting or prompting sessions from Blossom. The ACP proxy. Reading transcript files. Subagents as sessions of their own.

## Tasks

### The adapter

Built in `adapters/gemini`, a workspace with the commit scope `gemini`.

- `adapters/gemini/settings.json` holds six command hooks, one per event the adapter translates, each named `blossom`. Each is the same command with the name of its own event in it, here for `BeforeAgent`:

  ```sh
  { case ${GEMINI_SESSION_ID-} in ''|*[!0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._-]*|<65 question marks>*) ;; *) /usr/bin/curl -q --silent --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/gemini/socket" --header "Blossom-Process: $PPID" --json "{\"session_id\":\"${GEMINI_SESSION_ID}\",\"hook_event_name\":\"BeforeAgent\"}" http://localhost/ || /usr/bin/true;; esac; } >/dev/null 2>&1
  ```

- The hook reads nothing of the payload Gemini CLI writes to it. It sends the identifier Gemini CLI puts in `GEMINI_SESSION_ID`, the same as the `session_id` of the payload (*source*: `hookRunner.ts`, the environment of `executeCommandHook`), and the name of its event. The payload holds the prompt, the input of a tool, the content of a file being written and the output of a command, and a process that took the socket would otherwise read all of it. The identifier is sent only when it is 64 letters, digits, dots, dashes and underscores at most, so it can neither break the JSON nor grow the command; Gemini CLI makes a UUID, and `--session-id` and the ACP `session/load` take letters, digits, `-` and `_` of any length (*source*: `cli/src/config/config.ts`, line 449; `cli/src/acp/acpSessionManager.ts`). The characters are listed one by one in the `case`, because `bash` 3.2 reads a range such as `a-z` by the locale, and under UTF-8 it took `é` (*tested*). Gemini CLI writes the payload anyway and ignores the broken pipe when the hook does not read it (*source*: `hookRunner.ts`, the `EPIPE` handler).
- The hook of `BeforeAgent`, which runs once per prompt, also runs `terminalCapture` of the SDK before `curl` and sends what it finds with `terminalHeaders`; see [../decisions/place.md](../decisions/place.md). The variables it reads, `TERM_PROGRAM`, `TMUX_PANE` and the rest, are none that the redaction of Gemini CLI drops, which drops names with `TOKEN`, `SECRET`, `PASSWORD`, `PASSWD`, `KEY`, `AUTH`, `CREDENTIAL`, `CREDS`, `PRIVATE` or `CERT` and values that look like keys (*source*, at `v0.72.0`: `environmentSanitization.ts`), and none of the names Gemini CLI replaces in the text of a command. Under `--sandbox` the walk of `/bin/ps` may be refused; the shell then keeps no device, sends the variables it has and prints nothing.
- The variable is written `${GEMINI_SESSION_ID}`, with braces: Gemini CLI replaces the text `$GEMINI_SESSION_ID` in a command with a quoted value before it runs it (*source*: `hookRunner.ts`, `expandCommand`), which would break the JSON. A test checks that no command holds a name it replaces.
- The whole command, the `case` included, writes to `/dev/null`: `bash` traces the `case` too when `SHELLOPTS` turns tracing on (*tested*). None has a matcher, so each runs for every tool and every notification. None sets a `timeout`: `curl` ends within a second, and Gemini CLI's own is sixty.
- The listener is `listenForHooks` of the SDK, with no event that awaits a decision: every post gets an empty response at once and is observed afterwards, in the order it came.
- The adapter keeps one entry per `session_id`: its status and the process that last reported for it. It reports a status only when it changes. An event that names no process keeps the one the session had.
- A session it does not know is started by an event that gives it a status, `BeforeAgent`, `BeforeTool`, `AfterTool`, `AfterAgent` or `Notification`, and by no other. `SessionStart`, `SessionEnd` and an event it does not know start nothing.
- `BeforeTool` does not end a wait. Gemini CLI checks the calls of a batch side by side (*source*: `scheduler.ts`, the `Promise.all` of the validation), so the `BeforeTool` of another call can come while a dialog is open, and a call always fires its own `BeforeTool` before its `Notification`. `AfterTool` does end it, because a tool that ran was answered, also when it is the tool of another call or of a subagent that runs beside it; then the session shows working while Gemini CLI still waits.
- Every five seconds it asks whether the process of each session still exists, with `processExists` of the SDK, and closes the sessions whose process is gone.

| Gemini CLI event | The adapter sends |
|---|---|
| An event below that gives a status, with a `session_id` it does not know | `session/started`, before anything else. A started session is working |
| `BeforeAgent`, `AfterTool` | `working` |
| `BeforeTool` | `working`, unless the session waits for the user |
| `Notification` | `requires_action`. Never `session/request_permission`. `ToolPermission` is the only kind of notification in 0.71.1 (*source*: `core/src/hooks/types.ts`, `NotificationType`), and the hook does not send the kind |
| `AfterAgent` | `completed` |
| `SessionEnd` | `session/closed`, and the entry is forgotten. Nothing for a session it does not know |
| `SessionStart` and any other event | Nothing |
| No event: the process that last reported for a session no longer exists | `session/closed`, and the entry is forgotten. Asked every five seconds |

Verified on 1 December 2026 without Gemini CLI, with the tests in `adapters/gemini/tests`:

- Every command of the settings file, run by `bash -c` as Gemini CLI runs it, with a payload holding a prompt on standard input and `GEMINI_SESSION_ID` in the environment: with an adapter listening, each event arrived in order, with the process identifier of the program that started `bash` in its header, and with a variable `PPID` holding a line break and a second header in the environment it was still that process. What arrived was the identifier and the event and nothing else; the prompt never reached the socket (*tested* with `bash` 3.2.57 of macOS and curl 8.7.1; not tried with a newer `bash`).
- A `GEMINI_SESSION_ID` that is unset, empty, longer than 64 characters, or holds a blank, a quote, a line break, a `$` or a `/` sent nothing; a UUID, a name with a dot and an underscore, and 64 letters were sent (*tested*).
- With nothing listening, and with `~/.curlrc`, `~/.config/curlrc` and the files of `CURL_HOME` and `XDG_CONFIG_HOME` each holding a `write-out` that prints a denial on both streams, with functions named `curl` and `true` exported into the environment that print one too, and with `SHELLOPTS=xtrace` and a `PS4` that writes to standard error: every command printed nothing on either stream and exited with 0 (*tested*).
- With `-q` taken out, a `trace-ascii` line in those files made `curl` copy what it sends into a file of its choice; with `-q` nothing was written (*tested*).
- With a process on the socket that answers every post with a denial: without the redirection the hook printed the denial, and with it the hook printed nothing (*tested*).
- With a process on the socket that never answers, a hook ended after one second, printing nothing (*tested*).
- The listener gave the socket's folder the mode `0700` and the socket `0600`, answered every event with an empty response at once, also one named `PermissionRequest`, and took the header only when it was a positive integer (*tested*).
- The translation above, with sequences of events read from the source, not captured from a run: a first prompt, a turn, a confirmation that is approved, denied or arrives first, `/clear`, two sessions at once, a session closed and started again, and the events that change nothing (*tested* against those payloads, not against Gemini CLI).

- Done when: a real session in a trusted folder shows the Gemini CLI tile from its first prompt; the end of the turn turns it to done and the next prompt to working; a confirmation turns it to needs you and an approved tool back to working; closing the session removes it at once, and so does killing Gemini CLI, within five seconds; several sessions at once stay separate; closing Blossom ends the adapter.

### Installing the hooks

Documented in [`adapters/gemini/README.md`](../../adapters/gemini/README.md): trying the hooks in one session with `GEMINI_CLI_SYSTEM_DEFAULTS_PATH`, installing them in `~/.gemini/settings.json` with a `jq` command that writes a new file to review, a backup that is never overwritten and a copy that keeps a symbolic link and the mode, and removing them by the socket their command names.

Verified on 1 December 2026 on copies in a scratch folder, with `HOME` pointing at it, never on the user's files. Install and then remove gave back the original, compared with `jq -S`, for an empty object, for settings with no hooks, and for settings with the user's own hooks on the same events, one of them a `curl` to another socket. Installing twice and removing once gave back the original. A file of mode `600` kept its mode, and a symbolic link stayed a link while its target changed; an empty `hooks` came back without the key. A settings file with comments, which Gemini CLI accepts, made `jq` fail and was left as it was. The remove command also kept keys under `hooks` that are not lists, such as an old `enabled`, kept a hook of the user named `blossom` with another command and one with another name whose command names the socket, matched the socket by its path and the quote that closes it, so a hook named `blossom` that names a file next to the socket stays, and left the new files with the mode `600`. An event that held an empty list came back without that key. The copy for a user with no settings overwrote nothing that was there. Not verified: that Gemini CLI reads the merged file, and that `GEMINI_CLI_SYSTEM_DEFAULTS_PATH` adds the hooks to a session, which the source says.

- Done when: a user with Gemini CLI installed gets from nothing to a tile in the notch by following `adapters/gemini/README.md`, and back to the settings they had.

## Not verified

Each of these needs Gemini CLI installed and signed in. The checks use a temporary folder and never the user's own settings; the steps for the adapter are under "Checks by hand" in [`adapters/gemini/README.md`](../../adapters/gemini/README.md).

To watch the raw payloads without the adapter, write a settings file that logs every event, in one terminal, with `jq` installed:

```sh
T=$(mktemp -d) && cd "$T" && echo "$T"
jq -n --arg log "$T/events.log" '{hooks: (["SessionStart", "SessionEnd", "BeforeAgent", "AfterAgent", "BeforeTool", "AfterTool", "Notification"] | map({(.): [{hooks: [{name: "observe", type: "command", command: ("{ /bin/echo process $PPID session ${GEMINI_SESSION_ID}; /bin/cat; /bin/echo; } >> " + $log + " 2>/dev/null; /usr/bin/true")}]}]}) | add)}' > observe.json
GEMINI_CLI_SYSTEM_DEFAULTS_PATH="$T/observe.json" gemini
```

Trust the folder when Gemini CLI asks, work, and read `events.log` afterwards: each event is a line with the process that started its hook and the session of its environment, then its payload. Delete the folder when done. With it, check:

1. **The payloads.** That every event carries `session_id`, `hook_event_name` and the fields the table above names, that `Notification` carries `notification_type` `ToolPermission`, and that the session of the environment, which the hooks of the adapter send, is the `session_id` of the payload.
2. **The order of a confirmation.** Ask for `run the shell command touch probe.txt`. `BeforeTool`, then `Notification`, then the dialog; after an approval `AfterTool`, and after the answer `AfterAgent`.
3. **A denial.** Ask again and deny it in the dialog. Nothing should follow until the next prompt.
4. **An interrupt.** Ask for `count from 1 to 300, one number per line` and press `esc`. No `AfterAgent` should follow.
5. **A failure.** Start with `--model nonexistent-model-xyz` and ask `hi`. `AfterAgent` is expected, with `[no response text]`.
6. **`/clear`.** `SessionEnd` with reason `clear`, then `SessionStart` with source `clear` and a new `session_id`.
7. **Exit.** Whether `SessionEnd` with reason `exit` arrives when Gemini CLI is closed with `/quit` and with two `ctrl+c`.
8. **The process.** In a second terminal, `ps -ax -o pid,ppid,command | grep '[g]emini'` lists the processes of Gemini CLI. The process on every line of the log must be one of them, the same for the whole session, and it must still exist while the session waits at its prompt.
9. **A subagent.** Ask for a task that delegates to a subagent, such as `use the codebase investigator to find where hooks run`. Its tools should log `BeforeTool` and `AfterTool` with the `session_id` of the session, and no `AfterAgent` until the session's own turn ends.
10. **A headless run.** `GEMINI_CLI_SYSTEM_DEFAULTS_PATH="$T/observe.json" gemini -p hi` should log `BeforeAgent` and `AfterAgent` like a terminal session.
11. **`/resume` inside a session.** Run `/resume` and pick an earlier session. A `SessionEnd` for the current one is not expected.
12. **A sandbox.** Start with `--sandbox` and ask `hi`. Whether the hooks run, and whether a hook of the adapter can reach the socket from there, is not known.
13. **The terminal.** That the hook of `BeforeAgent` finds the terminal device of the session and the variables of its terminal, within about 50 ms, and that under `--sandbox` it still prints nothing.

## Not built

- **The ACP proxy**, described under "The Agent Client Protocol". It is the one way to answer a confirmation of Gemini CLI from Blossom, for sessions in an editor that speaks ACP.
- **A failed turn**, which needs a hook on every streamed chunk or a change in Gemini CLI.
- **How many subagents run**, which the payloads do not say.
