# Study: GitHub Copilot CLI as a sixth adapter

## Goal

GitHub Copilot CLI, the program `copilot`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its folder as context, its tool calls as steps and how many subagents run. Whether its approvals are answered from Blossom is left to the maintainer, below.

The request behind this study proposed reading `~/.copilot/session-state/<id>/events.jsonl`, and asked first whether Copilot CLI has hooks. **It has.** It runs command hooks on fourteen documented events, among them a `permissionRequest` that can allow or deny and a `notification` that says when a permission prompt or a question is shown. So, under the rule that no turn state is deduced from transcripts where hooks exist, the adapter is a hooks adapter like those of [cursor.md](cursor.md) and [gemini.md](gemini.md), and the session files are not read.

## How it was researched

Copilot CLI was not installed or run, and nothing under `~/.copilot` was read. Releases were current on 2 December 2026: the changelog's latest entry is 1.0.118 of 1 December, and the npm package `@github/copilot` is at 1.0.118 ([changelog](https://github.com/github/copilot-cli/blob/main/changelog.md)).

The program's source is not public. The repository [github/copilot-cli](https://github.com/github/copilot-cli) holds a README, the changelog, an install script, a container folder and `LICENSE.md`. The npm package holds only a loader, `npm-loader.js`, with a dependency on one binary package per platform, such as `@github/copilot-darwin-arm64`, and the license `SEE LICENSE IN LICENSE.md` ([package.json of 1.0.118](https://cdn.jsdelivr.net/npm/@github/copilot@1.0.118/package.json)). Unlike the Cursor bundle, there is no JavaScript to read without downloading and opening a binary. The binary was not downloaded.

Every statement below comes from reading:

- the documentation at docs.github.com, marked *documented* with the page. The main one is the [CLI hooks reference](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-hooks-reference), called "hooks reference" below;
- the changelog of `github/copilot-cli`, marked *changelog* with the version. It is a file in a public repository, so it counts as *source*;
- the open source (MIT) SDK, [github/copilot-sdk](https://github.com/github/copilot-sdk), whose `nodejs/src/generated/session-events.ts` is generated from the schema of the events "emitted by the Copilot CLI runtime", marked *source: SDK*.

A statement marked *supposed* is an inference from the others and is not confirmed. Nothing is marked *tested*.

## The mechanisms

| Mechanism | What it says | Sessions it sees | Permissions and questions | Verdict |
|---|---|---|---|---|
| Hooks | Fourteen events; each runs a command, an HTTP request or a prompt (*documented*: hooks reference) | Every session that loads the user's hooks folder, `-p` runs included (*changelog* 1.0.78, 1.0.92) | `permissionRequest` answers allow or deny; `notification` says when a permission prompt or a question is shown; a question cannot be answered. See below | Chosen |
| Agent Client Protocol, `copilot --acp` | ACP over stdio or a TCP port on `127.0.0.1`; public preview (*documented*: [acp server](https://docs.github.com/en/copilot/reference/copilot-cli-reference/acp-server); [GitHub changelog, 28 January 2026](https://github.blog/changelog/2026-01-28-acp-support-in-copilot-cli-is-now-in-public-preview/)) | The sessions its clients create or load. The page names no way to see a session typed in a terminal (*documented*, by omission) | Answered by the client | Not the user's sessions |
| SDK and server mode | The SDK drives the CLI over JSON-RPC (*source*: [copilot-sdk](https://github.com/github/copilot-sdk)); `--server` and `--stdio` are hidden options (*changelog* 1.0.107) | The sessions of the server the SDK talks to (*supposed*) | Answered by the SDK client | Not the user's sessions |
| Prompt mode, `-p --output-format json` | JSON lines of one run (*changelog* 1.0.109) | Only the run the reading program started | None | Not the user's sessions |
| OpenTelemetry | Spans `invoke_agent`, `chat`, `execute_tool`, with `gen_ai.conversation.id`; no prompt content by default; off until an environment variable enables it (*documented*: [OpenTelemetry reference](https://docs.github.com/en/copilot/reference/enterprise-administrators/opentelemetry-reference)) | Sessions started with those variables set | No documented span for a pending prompt | Needs the user's environment changed and a collector in Blossom |
| Session files | `~/.copilot/session-state/<id>/events.jsonl` (*documented*: [configuration directory](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-config-dir-reference)) | Every session | Questions never written; see below | Holds the prompts; not needed |

MCP is the other direction: a server the agent calls when the model wants a tool.

## The Agent Client Protocol

`copilot --acp` exists since 0.0.397 (*changelog*). As for Gemini CLI, Cursor and OpenCode, the client of ACP is the program that creates the session and types the prompts. A session the user starts by typing `copilot` is another process. ACP sessions appear in session history (*changelog* 1.0.107), but nothing documented lets an ACP client attach to a terminal session. So ACP gives Blossom no direct way to see the user's sessions.

## Copilot CLI hooks

### Where hooks come from

- A hooks file is `{"version": 1, "hooks": {"<event>": [entries]}}`. An entry has `type` (`command` by default, `http` or `prompt`), `bash`, `powershell` or `command` (the cross-platform fallback), or `exec` with `args` to run a program without a shell, and `cwd`, `env`, `timeoutSec` (30 by default) and `matcher` (*documented*: hooks reference).
- The CLI combines, in order: policy hooks in `/etc/github-copilot/policy.d/*.json`; the repository's `.github/hooks/*.json`, the `hooks` of `.github/copilot/settings.json` and `settings.local.json`, and of `.claude/settings.json` and `settings.local.json`; the user's `~/.copilot/hooks/*.json` and the `hooks` of `~/.copilot/settings.json`; then plugins (*documented*: hooks reference). `COPILOT_HOME` replaces `~/.copilot` whole (*documented*: configuration directory).
- **The user's folder takes whole files.** A file of Blossom's own, such as `~/.copilot/hooks/blossom.json`, adds hooks without touching any file of the user. Malformed entries of a file in that folder are dropped and its valid siblings still load (*documented*: hooks reference).
- Repository hooks "require workspace admission", the folder trust of the CLI; the page says nothing of the user's hooks folder and trust (*documented*: hooks reference). `disableAllHooks` in a repository's settings skips every source but policy, and managed settings can allow managed hooks only (*documented*).
- Event names are camelCase, with fields in camelCase and `timestamp` in milliseconds. PascalCase names, compatible with VS Code, give snake_case fields, `hook_event_name` and an ISO 8601 `timestamp` (*documented*: hooks reference; *changelog* 1.0.6).

### How a command hook runs

- The payload is JSON. The documentation never says where it arrives; its examples read it with `INPUT="$(cat)"` and test hooks by piping JSON into them (*documented*: [use hooks](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks), [tutorial](https://docs.github.com/en/copilot/tutorials/copilot-cli-hooks)). So it is standard input (*supposed*, from the examples).
- Exit status 0: standard output is read as JSON when there is any. Status 2: a warning, and a deny for `preToolUse` and `permissionRequest`. **Any other status is ignored, except for `preToolUse`, where it denies the tool call.** A timeout is ignored for every event (*documented*: hooks reference). So a `preToolUse` hook of Blossom that fails, a `curl` with nothing listening for instance, would deny every tool unless it always exits 0.
- Output is bounded at 10 MiB; no limit on the input is documented (*documented*).
- Command hooks get `COPILOT_HOOK_DEPTH` and `COPILOT_HOOK_DIR` (*changelog* 1.0.107, 1.0.118). No variable names the session or the process; the identifier is `sessionId` in the payload (*documented*). Which process starts the shell, and so what `$PPID` is, is not documented.
- HTTP hooks need `https://` for `preToolUse` and `permissionRequest`, or loopback with `COPILOT_HOOK_ALLOW_LOCALHOST=1` (*documented*). Blossom rejected loopback ports in [../decisions/socket.md](../decisions/socket.md), so hooks are command hooks posting to a Unix socket.

### The events

Every payload carries `sessionId`, `timestamp` and `cwd`, except where noted (*documented*: hooks reference).

| Event | When (*documented*) | Its fields (*documented*) | The adapter reports |
|---|---|---|---|
| `sessionStart` | A session starts or resumes | `source`, `initialPrompt` | Nothing: a session shows when it starts working, as decided for Claude Code |
| `userPromptSubmitted` | The user submits a prompt | `prompt` | Working, and the session started if it was unknown; the folder from `cwd` |
| `preToolUse` | Before each tool | `toolName`, `toolArgs` | The tool in use; a step |
| `postToolUse`, `postToolUseFailure` | After a tool succeeds, or fails | `toolName`, `toolArgs`, `toolResult` or `error` | The step completed or failed |
| `agentStop` | The main agent finishes a turn | `transcriptPath`, `stopReason` (`end_turn`), `stop_hook_active` | Done |
| `errorOccurred` | An error during execution | `error`, `errorContext`, `recoverable` | Failed when not recoverable (*supposed*: what ends a failed turn is not documented) |
| `sessionEnd` | The session ends; in `-p`, after each turn (*changelog* 1.0.78) | `reason`: `complete`, `error`, `abort`, `timeout`, `user_exit` | The session closed |
| `subagentStart`, `subagentStop` | A subagent starts, ends; not for the built-in `general-purpose` agent | `agentName`, `agentId`, `agentType` | The count of subagents |
| `notification` | Asynchronous, never blocks | `notification_type`, `message`, `title` | `permission_prompt` and `elicitation_dialog`: the session needs you |
| `permissionRequest` | Before the permission service runs | `toolName`, and `toolInput` named for the sandbox case | See "Permissions" |
| `userPromptTransformed`, `preCompact` | | | Not installed |

- Hooks inside a subagent also get `agentId`, `agentType` and `parentAgentId` (*documented*), and fire for its tool calls (*changelog* 1.0.49). So the adapter can leave a subagent's calls out of the steps, as the other adapters do (*supposed*: that a subagent's payload keeps the `sessionId` of the session).
- The `permission_prompt` notification fires only when a prompt is actually shown, not when Assisted Permissions approves on its own (*changelog* 1.0.26, 1.0.111).

### Permissions

- `permissionRequest` answers `{"behavior": "allow" | "deny", "message", "interrupt"}`; empty output falls through to the normal flow; requests of the kinds `read` and `hook` never reach it; a request to leave the sandbox can only be denied (*documented*: hooks reference). Its input fields are not listed: only `toolName`, which its `matcher` tests, and `toolInput` are named (*documented*).
- **It runs before the rules.** It fires "before the permission service runs" and can short-circuit rule checks, session approvals and auto-approval (*documented*). So a hook that waits for Blossom would hold calls the user's own rules would have allowed at once, and the terminal would show nothing while it waits (*supposed*: the order is documented, what the terminal shows meanwhile is not).
- `notification` with `permission_prompt` says that the terminal now asks, without the tool or a way to answer. The prompt's end is the next event of the session (*supposed*, as for the `Notification` of Claude Code in [adapter.md](adapter.md)).

### Questions

The tool `ask_user` asks the user a clarifying question, and is named `AskUserQuestion` in the format of VS Code (*documented*: hooks reference). No hook output carries an answer: `permissionRequest` has no field for one and `preToolUse` can only change the arguments (*documented*, by the output fields listed). So Blossom can show that a question waits, from `elicitation_dialog`, and cannot answer it.

### The hooks of Claude Code run too

Copilot CLI reads the hooks of a repository's `.claude/settings.json` and `settings.local.json`, not the user's `~/.claude/settings.json` (*documented*: hooks reference; *changelog* 1.0.12). Blossom writes Claude Code's hooks into the user's file ([../decisions/connecting.md](../decisions/connecting.md)), so by default they do not run in Copilot. A user who copied them into a project would send Copilot's events, in snake_case, to the socket of the Claude Code adapter (*supposed*). Whether that adapter starts a session from them was not checked.

## The session files

What the request proposed, for the record:

- **Path.** `~/.copilot/session-state/<id>/`, with `events.jsonl` and workspace artifacts (*documented*: configuration directory). The format was introduced in 0.0.342, 15 October 2025, replacing `~/.copilot/history-session-state` (*changelog*).
- **Stability.** Listed among "automatically managed files" that "you generally should not edit"; no schema is documented (*documented*). The event types are those of the SDK's generated schema, whose envelope is `id`, `timestamp`, `parentId`, `type`, `data` and `ephemeral`, the last "always true for events that are transient and not persisted to the session event log on disk" (*source: SDK*). That the file is that schema line by line is *supposed*.
- **What it could show.** `session.start` (`sessionId`, `context`, `startTime`), `user.message`, `assistant.turn_start` and `assistant.turn_end` (`turnId`), `tool.execution_start` and `tool.execution_complete`, `subagent.started`, `session.shutdown` (`shutdownType`) (*source: SDK*).
- **What it cannot.** `session.idle`, `user_input.requested` and `elicitation.requested` are always ephemeral, so the end of a whole turn and every question are never on disk; `permission.requested` may or may not be (*source: SDK*). An `assistant.turn_end` may close one model turn of several in one prompt (*supposed*).
- **Privacy.** `user.message` holds `content`, the prompt, and `transformedContent`; the messages and tool results hold the output (*source: SDK*). Docs call the folder "the complete record of each session" ([session data](https://docs.github.com/en/copilot/concepts/agents/copilot-cli/chronicle)). An adapter reading it would have to read only bytes appended after it opened the file, cap a line (1 MiB), parse only `type`, `id`, `turnId` and the tool name, never keep or log a line, never send any content, and read only sessions active since Blossom started. Every prompt would still pass through its memory.

## Is reading the files worth it

No. The rule is that no turn state is deduced from transcripts where hooks exist; Copilot has hooks that cover every event the files would give and two they cannot, the permission prompt and the question. The files would add an undocumented format, the prompts in the adapter's memory, and no question. Copilot would not be the first adapter that reads logs.

## Shape of the adapter

1. A process Blossom launches, listening on `~/Library/Application Support/Blossom/copilot/socket` with the rules of [../decisions/socket.md](../decisions/socket.md).
2. One file of Blossom's own, `~/.copilot/hooks/blossom.json`, `version` 1 and camelCase events: `userPromptSubmitted`, `preToolUse`, `postToolUse`, `postToolUseFailure`, `agentStop`, `errorOccurred`, `sessionEnd`, `subagentStart`, `subagentStop`, `notification`. No `permissionRequest` in the first version; see the options.
3. Each entry uses the field `command`, so the rule of [../decisions/connecting.md](../decisions/connecting.md), "a hook is Blossom's when its `command` contains `--unix-socket ...`", holds. Which shell runs `command` on macOS is not documented.
4. Each command runs `/usr/bin/curl -q`, sends all it writes to `/dev/null` and ends with `|| /usr/bin/true`: a `preToolUse` that exits with anything but 0 denies the tool. `exec` with `args` is not used for that reason: without a shell, a failed `curl` is a denial.
5. What reaches the adapter: either the whole payload, read and dropped but for the named fields, as the Claude Code adapter does; or only `sessionId`, the event, `toolName`, `notification_type`, `agentId` and `cwd`, cut out in the hook, as the Cursor adapter does. The second needs the order of fields, which only a run shows, since the source is closed. Either way nothing of `prompt`, `toolArgs`, `toolResult`, `message` or `error` is kept, logged or sent to Blossom.
6. The process of a session: `Blossom-Process: ${PPID-}`, watched as for Cursor, if a run shows that `$PPID` is the `copilot` process (*supposed*).
7. The adapter never sends `elicitation/create`, and `session/request_permission` only if option B is taken.

## Options

| Option | What it gives | Cost |
|---|---|---|
| A. Hooks, observing | Sessions, status, tool, steps, subagents, folder; "needs you" for a permission prompt or a question | A package, a template and the folder target; no approval from the notch |
| B. A, plus `permissionRequest` held for Blossom | Allow and Deny from the notch | Every permission-checked call waits for Blossom before the user's rules; a closed or slow Blossom delays the terminal up to `timeoutSec`; needs a run to see what the terminal shows |
| C. Session files | Sessions, turns, tools | Against the rule; undocumented format; reads prompts; no question, no pending permission |
| D. ACP or SDK proxy | Approvals and questions of the sessions it starts | Not the user's terminal sessions |
| E. OpenTelemetry collector | Sessions and tool spans | The user sets environment variables; no pending permission; a receiver in Blossom |

**Recommendation: A**, the most conservative, as Cursor and Gemini CLI were built; B only after the hand check of what the terminal shows while a `permissionRequest` hook waits.

## Decisions for the maintainer

1. Build a sixth adapter for Copilot CLI with hooks (A), and not from the session files (C).
2. Write Blossom's own file `~/.copilot/hooks/blossom.json` rather than merge into `~/.copilot/settings.json`. Disconnect then leaves `{"version": 1}` or deletes the file: which.
3. Answer permissions from Blossom (B), or only show that one waits (A).
4. Payload to the adapter: whole, read and dropped (Claude Code model), or cut in the hook (Cursor model).
5. `COPILOT_HOME` is not followed, as `CODEX_HOME` is not.
6. Identifier `copilot`, program `copilot`, commit scope `copilot`.

## Scope

The adapter in `adapters/copilot`, written with the TypeScript SDK; its template `hooks/blossom.json` with the target `.copilot/hooks/blossom.json`; `copilot` in the commands of [../decisions/connecting.md](../decisions/connecting.md) and the table of [../architecture/adapters.md](../architecture/adapters.md). No protocol change.

## Out of scope

Reading `~/.copilot/session-state` or `session-store.db`. Answering a question. ACP, SDK and OpenTelemetry. Repository and policy hooks. Copilot in the cloud, which reads only `.github/hooks` of the repository it clones (*documented*).

## Tasks

### The adapter

Built in `adapters/copilot`, with the commit scope `copilot`.

| Event | The adapter sends |
|---|---|
| `userPromptSubmitted` of a session it does not know | `session/started`, the name of the folder of `cwd` as title and context; working |
| `userPromptSubmitted` | Working; after a turn that ended, the steps start again |
| `preToolUse` without `agentId` | Working, the tool as the activity and a step in progress |
| `postToolUse`, `postToolUseFailure` without `agentId` | The oldest running step of that tool completed or failed |
| `subagentStart`, `subagentStop` | The count of running subagents |
| `notification` `permission_prompt` or `elicitation_dialog` | Needs you, until the next event of the session |
| `agentStop` | Completed; running steps fail, subagents stop counting |
| `errorOccurred` with `recoverable` false | Failed |
| `sessionEnd` | `session/closed`; nothing for a session it does not know |
| Any other event of a session it does not know | Nothing |

- Done when the tests cover every row with payloads written from the hooks reference, every command run by `zsh` and `bash` against a listener, with nothing listening (exit 0, nothing printed), with a hostile `curl` configuration, and with payloads larger than 1 MiB; and `bun run lint`, `build` and `test` pass.

## Not verified

Each needs `copilot` signed in, in a home folder of its own.

1. That the payload arrives on standard input, and the order of its fields.
2. Which shell runs `command`, and whether `$PPID` is the `copilot` process for the whole session.
3. That `~/.copilot/hooks/*.json` loads in an untrusted folder, and whether a file added while a session runs is read.
4. That a subagent's hooks carry the session's `sessionId`.
5. What ends an interrupted or failed turn: `agentStop`, `errorOccurred`, or nothing.
6. That `notification` carries `sessionId`, and what `message` holds.
7. For B: the input of `permissionRequest`, and what the terminal shows while its hook waits.
