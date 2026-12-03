# Phase 17: OpenCode adapter

## Goal

OpenCode, the open source coding agent of Anomaly, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps and how many subagents run, and its permission requests and its questions of one choice, answered from Blossom.

It takes "bring your own agent" beyond Claude Code, Codex and Gemini CLI. Its decisions are provisional, each the most conservative option found, and are listed in [README.md](README.md) under "OpenCode adapter".

## How it was researched

OpenCode is open source under the MIT license, at [github.com/anomalyco/opencode](https://github.com/anomalyco/opencode); `github.com/sst/opencode` redirects there. Two release lines were current on 1 December 2026: 2.x, whose latest release is `v2.4.3` of 29 November, and 1.x, whose latest is `v1.19.6` of 17 November ([releases](https://github.com/anomalyco/opencode/releases)). The documentation at [opencode.ai/docs](https://opencode.ai/docs) describes 2.x.

OpenCode was not run for this research: running it needs home and state folders of its own, so that nothing is written to the user's, and a provider to answer.

Every statement below comes from reading:

- the source at the tag `v2.4.3`. A statement marked *source* names the file from the root of the repository, and links it where it helps;
- the source at the tag `v1.3.13`, for what differs in 1.x, marked *source 1.3.13*;
- the documentation, marked *documented* with the page.

A statement marked *supposed* is an inference and is not confirmed. Nothing about OpenCode is marked *tested*. What is marked *tested* is the adapter's side alone: its client against a server in the tests that speaks what the source says.

## The mechanisms

| Mechanism | What it says | Sessions it sees | Permissions and questions | Verdict |
|---|---|---|---|---|
| The background service of 2.x | Every event of every session on an HTTP stream of server-sent events, `GET /api/event`, with routes to read a session and to reply (*source*: `packages/protocol/src/groups/event.ts`, `permission.ts`, `session.ts`) | Every session of the user: by default the terminal, the desktop app and `opencode run` all connect to one shared service per user (*source*: `packages/cli/src/services/server-connection.ts`; *documented*: [cli](https://opencode.ai/docs/cli/)) | Seen and answered: `POST /api/session/:sessionID/permission/:requestID/reply` and `POST /api/session/:sessionID/form/:formID/reply`. The first reply wins, and the terminal withdraws its own prompt | Chosen |
| Plugins | Code that OpenCode loads into its own process from `.opencode/plugins/` of a project, the user's configuration folder or an npm package, with a hook on every event (*documented*: [plugins](https://opencode.ai/docs/plugins/)) | The sessions of the process that loaded it | Through the client the plugin is given | Code of Blossom running inside OpenCode, installed in a folder of the user, with an API that changed between 1.x and 2.x (*source*: `packages/plugin/src/README.md`, which points to a migration guide) |
| Agent Client Protocol, `opencode acp` | ACP over stdio, with OpenCode as the agent; it starts "a private OpenCode server for its own use" and "doesn't connect to the shared background service" (*documented*: [acp](https://opencode.ai/docs/acp/)) | Only the sessions its client creates | Answered by that client | Not the user's sessions |
| The server of 1.x | `GET /event` per directory, only when the user starts OpenCode with `--port`, `--hostname` or `--mdns` or sets `server.port`: the terminal of 1.3.13 opens no port by default (*source 1.3.13*: `packages/opencode/src/cli/cmd/tui/thread.ts`) | The sessions of that one process | Answered over HTTP | Would change how the user starts OpenCode; not built |

So the adapter is a client of the background service, which OpenCode itself runs: nothing is installed in OpenCode and nothing of its configuration changes. It covers 2.x only. A 1.x user has nothing to connect to without starting OpenCode differently, and a plugin for 1.x would be a second adapter for a line that 2.x replaces; neither is built.

## The Agent Client Protocol

OpenCode speaks ACP as an agent, `opencode acp`, for an editor that starts it. That process keeps a server of its own and does not see the sessions of the shared service (*documented*: [acp](https://opencode.ai/docs/acp/)). So, as for Gemini CLI and the Cursor CLI, ACP does not let Blossom see the sessions the user runs elsewhere. What gives the direct adapter here is not ACP but the shared service, which already speaks the events Blossom needs. Names the adapter sends to Blossom still follow ACP where the protocol of Blossom does.

## The background service

### Finding it

- The service registers itself in a file, `$XDG_STATE_HOME/opencode/service.json`, or `~/.local/state/opencode/service.json` when `XDG_STATE_HOME` is unset or empty, written with the mode `0600`: `url`, `pid`, `version`, an optional `id` and the `password` of the service (*source*: `packages/client/src/service-probe.ts`, `fallback`; `packages/client/src/effect/service.ts`, `Info`; `packages/cli/src/services/service-registration.ts`). "That file is the complete discovery contract — reading it is all a client needs to connect" (*source*: `packages/client/src/effect/service.ts`).
- The password is sent as basic authentication with the user name `opencode` (*source*: `service-probe.ts`, `headers`). `GET /api/info` answers the version and the process of the service (*source*: the same file, `probeResult`).
- The service listens on `127.0.0.1` unless its configuration names another host (*source*: `packages/cli/src/server-process.ts`, the default `hostname`).
- A client never needs to start the service to read it: `discover` reads the file and asks for health without spawning anything (*source*: `effect/service.ts`, `discover`).

### What it says

- `GET /api/event` is a stream of server-sent events, each a `data:` line of JSON, across every folder the service serves, with an optional `types` filter; "a slow consumer overflows and fails the stream, and events during disconnection are missed" (*source*: `packages/protocol/src/groups/event.ts`; `packages/client/src/promise/generated/client.ts`, `sse`, which refuses an event above 16 MiB). The first event is `server.connected`.
- Every event is `{ id, created, type, data, location? }`, and `location` names the folder (*source*: `packages/schema/src/event.ts`, `ephemeral` and `durable`; `packages/schema/src/location.ts`).
- The events the adapter reads (*source*: `packages/schema/src/session-event.ts`, `permission.ts`, `form.ts`):

| Event | Data | The adapter reports |
|---|---|---|
| `session.created` | `sessionID`, `parentID` for a subagent, `location.directory`, `title` | Nothing; it remembers the parent and the folder |
| `session.execution.started` | `sessionID` | Working, and the session started if it was unknown |
| `session.execution.succeeded` | `sessionID` | Done |
| `session.execution.failed` | `sessionID`, `error` | Failed; the error is not read |
| `session.execution.interrupted` | `sessionID`, `reason`: `user`, `shutdown`, `superseded`, `inactivity` | Done: it is the user's turn |
| `session.tool.input.started` | `sessionID`, `id`, `name` | The tool in use, and a step |
| `session.tool.success`, `session.tool.failed` | `sessionID`, `id`, and what the tool returned | The step completed or failed. What it returned reaches the adapter with the event and is dropped unread |
| `session.deleted` | `sessionID` | The session closed |
| `permission.asked` | `id`, `sessionID`, `action` such as `shell`, `edit` or `webfetch`, `resources`, the commands or paths it is about | A permission request, Allow or Reject |
| `permission.replied` | `sessionID`, `requestID`, `reply` | The request withdrawn: it was answered elsewhere |
| `form.created` | `form`: `id`, `sessionID`, `title`, `fields` | A question when it is one question of one choice; otherwise the session needs you |
| `form.replied`, `form.cancelled` | `id`, `sessionID` | The question withdrawn |

- A turn is an execution: `session.execution.started`, then exactly one of `session.execution.succeeded`, `failed` or `interrupted` (*source*: `packages/core/src/session/execution.ts`, the publication of `Started` and `publishTerminal`). OpenCode's own client follows a session the same way (*source*: `packages/client/src/solid/data.ts`). The schema also defines `session.status` and `session.idle`, which nothing in 2.4.3 publishes (*source*: a search of `packages` for them finds only their definition and the fixtures of tests); the adapter does not subscribe to them, since the `types` filter refuses a type the manifest no longer lists (*source*: `packages/protocol/src/groups/event.ts`, `query`).
- The stream sends a comment, `: heartbeat`, every fifteen seconds (*source*: `packages/server/src/handlers/event.ts`).
- `GET /api/session/active` lists the sessions whose agent runs now (*source*: `packages/protocol/src/groups/session.ts`, `session.active`); OpenCode's own client reads it when it connects.
- `GET /api/session/:sessionID` answers the session with its `parentID` and `location` (*source*: `packages/protocol/src/groups/session.ts`, `session.get`; `packages/schema/src/session.ts`, `Info`). The adapter asks it once for a session it did not see created.

### Subagents

A subagent is a session of its own whose `parentID` is the session that started it (*source*: `packages/core/src/tool/plugin/subagent.ts`). Blossom never shows a subagent as a session ([../decisions/sessions.md](../decisions/sessions.md)): the adapter follows the parents up to the session the user started, counts its subagents that are busy, and raises their permission requests and questions in it.

### Permissions

- A permission request is `{ id, sessionID, action, resources, save?, metadata?, source?, message? }`; for a shell command `action` is `shell` and `resources` the commands it runs (*source*: `packages/schema/src/permission.ts`; `packages/core/src/shell/permissions.ts`).
- The reply is `{ decision: "once" | "always" | "reject", message? }` (*source*: `packages/protocol/src/groups/permission.ts`, `session.permission.reply`). The adapter offers Allow, which replies `once`, and Reject. It does not offer Always: what `always` saves is the list `save`, which the panel would not show.
- The terminal asks at the same time; whichever answers first wins, and the other sees `permission.replied` (*supposed*, from the reply route answering an error for a request that is no longer pending: `PermissionNotFoundError`).

### Questions

- The question tool of OpenCode asks through a form: one field per question, keyed `q0`, `q1`, ..., of type `string` with its options for a single choice and `multiselect` for several; every field allows a custom answer (*source*: `packages/core/src/tool/plugin/question.ts`, `toField`). The answer is `{ answer: { q0: "<label>" } }` (*source*: `packages/schema/src/form.ts`, `Reply`).
- Blossom asks one question of one to four options: a form of exactly one field of type `string` with one to four options becomes `elicitation/create`, the description of the field as the question, else its title, else the title of the form. Any other form, several questions, a multiple choice, no option, more than four, another type, makes the session need you, and the user answers in OpenCode.
- An MCP server's request for input is a form too, owned by the session `global` when it has none (*source*: `form.ts`, the comment on `sessionID`). The service describes no such session, so the adapter leaves its forms, and any request of a session the service cannot describe, to OpenCode.
- A field with a `format`, a `pattern` or a length is not asked in Blossom: an option could fail it, and the reply would be refused.

## Shape of the adapter

1. The adapter is a process Blossom launches. It reads the registration file every two seconds until it finds a service, and again whenever the stream ends. It reads the file without following a link and without waiting on a pipe, and only when it is a regular file of the user that no one else can read or write, of 64 KiB at most.
2. It connects only to `http:` on `127.0.0.1`, `localhost` or `[::1]`, with nothing but a port after the host, only while the process the file names exists and is the user's, and never follows a redirect. A file left by a service that crashed names a process that is gone, so the password is not sent to whatever took its port since, another user's process included. A process of the same user that takes the port and the identifier is not told apart.
3. It subscribes to the events above with the `types` filter, so the service sends nothing else, then starts the sessions `GET /api/session/active` lists, then reads the events one at a time, in order. Five seconds without an answer to the subscription, forty-five seconds without a byte on the stream, or an event larger than 16 MiB of text end the stream, and the adapter connects again.
4. It sends Blossom only what the table says. A session is named after the repository and the branch of its folder, or its folder, not after the title OpenCode generates from the first prompt, and a step after what its tool does, from its name; see [../decisions/names.md](../decisions/names.md). The input and output of a tool, and the metadata of a permission, reach the adapter inside their events and are dropped unread. The title of a permission request is its action and its resources, which are what the user approves, cut to 16 KiB. A reply that the service refuses or does not answer makes the session need you.
5. When the stream ends, every session closes and every pending request is withdrawn: the service stopped or restarted, and the events in between are lost. Sessions come back with their next event.
6. Nothing is written to disk and nothing leaves the machine: the service is on the loopback interface.
7. A session carries no terminal: OpenCode reports through its background service, which runs in no terminal, and no event names the terminal or the process of the client the user types in. A permission request carries its title alone: for a command, `resources` are the parts OpenCode parsed, not the command (*source*: `packages/core/src/shell/permissions.ts`), and the `metadata` of an edit is a record the schema leaves open, whose `files` hold unified diffs that the patch tool shortens by the indentation they share and that do not say a file moves (*source*: `packages/core/src/tool/plugin/patch.ts`, `trimDiff`; `packages/schema/src/permission.ts`). Showing them would show something other than what runs.

## Acting on sessions

Step 3 of [acting.md](acting.md) for OpenCode: the adapter's side of `session/new`, `session/prompt`, `session/cancel` and `session/close`. The maintainer tried it by hand against a real OpenCode on 3 December 2026, and it worked, as surface 30 of [checks.md](checks.md) asks before an adapter declares a capability; checks 14 to 25 of [the adapter's guide](../../adapters/opencode/README.md#checks-by-hand), which cover checks 12 and 13 of [acting.md](acting.md#not-verified), are the list to run again when OpenCode or the adapter changes. Read on 2 December 2026 from the source at the tag `v2.4.3`, commit [`4e517ca4`](https://github.com/anomalyco/opencode/tree/4e517ca4987fd57daffef1b47dd16c31c165b114), still the latest release that day, and the [server](https://opencode.ai/docs/server/) and [permissions](https://opencode.ai/docs/permissions/) pages of the documentation. The research did not run OpenCode; the adapter was tested against a server in the tests that speaks what the source says, before the maintainer's trial.

### What was read

| Question | Answer | Marked |
|---|---|---|
| Create a session in a folder | `POST /api/session` with `location.directory`; `agent`, `model` and `permissions` are optional. The answer is `{ data: Session.Info }` with its `id`, `ses_` and more | *documented*: server, "Create a session at the requested location"; *source*: `packages/protocol/src/groups/session.ts`, `session.create` |
| Which agent and model | None given: the session uses the configured default agent, else `build`, else the first agent that is not a subagent or hidden, and the model the user selected | *source*: `packages/core/src/agent.ts`, `selectedDefault`; `packages/core/src/session/context.ts` |
| What a new session may do | Every agent starts with `{action: "*", resource: "*", effect: "allow"}`: nothing asks unless a rule says so. Rules are ordered and the last match wins; no match asks | *documented*: permissions; *source*: `packages/schema/src/agent.ts`, `Info.default`; `packages/core/src/permission/policy.ts` |
| Rules of one session | `permissions` of the session are evaluated after the agent's, "the last matching rule wins". Approvals saved with "always" then settle what still asks, and never a `deny`; a plugin may change the result. Children inherit the rules of their parent | *source*: `packages/schema/src/session.ts`, `permissions`; `packages/core/src/permission.ts`, `configured` and `evaluateInput`; `packages/core/src/session.ts`, `create`; *documented*: permissions, "never override a configured `deny`" |
| The actions | `shell` for commands, `edit` for `edit`, `write` and `patch` | *documented*: permissions |
| The rules of the default agent | `GET /api/agent` with `location[directory]` lists the agents of that folder, the selected default first, each with its `mode`, `hidden` and `permissions` | *source*: `packages/protocol/src/groups/agent.ts`, `packages/core/src/agent.ts`, `list` |
| Send a message | `POST /api/session/:id/prompt` with `text`; `delivery` is `steer` by default, which joins a turn that works before its next model call; the agent starts unless `resume` is false, and a staged revert is committed first. It "returns once the message is queued, not when the agent finishes": the end is in the events `session.execution.*`. A session that does not exist answers `404` | *documented*: server; *source*: `packages/core/src/session/session.ts`, `prompt`; `packages/protocol/src/errors.ts` |
| The end of a turn | One `session.execution.succeeded`, `failed` or `interrupted` for each busy period, covering every message steered into it | *source*: `packages/core/src/session/execution.ts`, `settled` |
| Abort a turn | `POST /api/session/:id/interrupt`, which stops the agent "if it is running in this server process"; the interruption then publishes `session.execution.interrupted` with the reason `user` | *documented*: server; *source*: `execution.ts`, `interrupt` |
| Close a session | `DELETE /api/session/:id` deletes it and its children; `PATCH /api/session/:id` with `archived: true` archives it, and a later prompt unarchives it | *documented*: server, for deleting; *source*: `session.update` in `packages/server/src/handlers/session.ts` for archiving |
| A session open in the terminal | The terminal is a client of the service: its store admits each message enqueued in a session, from any client, and shows the turn | *source*: `packages/tui/src/context/data.tsx` uses `packages/client/src/solid/data.ts`, `session.inbox.enqueued`; that the terminal draws it is *supposed* |
| Another process | Executions are owned by the process that runs them; a standalone server, `opencode --standalone` or a service turned off, runs its own. Nothing in the service says a session is busy in another process | *source*: `packages/cli/src/services/server-connection.ts`; `execution.ts`, "Process-local execution" |

### What the adapter does

| Request | To the service |
|---|---|
| `session/new` | `GET /api/agent?location[directory]=<cwd>`, the first agent that is neither a subagent nor hidden; then `POST /api/session` with `location.directory` as Blossom sent it and the rules below, no agent and no model. It announces the session, named after its folder, and answers its identifier |
| `session/prompt` | `POST /api/session/:id/prompt` with `{ text }` alone; the answer is `end_turn` at `succeeded` or `failed`, and `cancelled` at `interrupted` or when the session is deleted. Only a session the adapter follows is accepted; `404` is unknown |
| A cancellation of that prompt | `POST /api/session/:id/interrupt`, then `cancelled` |
| `session/cancel` of any session the adapter follows, with no prompt of Blossom in flight, such as a turn started in OpenCode | `POST /api/session/:id/interrupt`, once; with a prompt in flight, the interrupt of that prompt is the only one. A session the adapter does not follow is refused as unknown and nothing is sent |
| The end of the adapter's input | `POST /api/session/:id/interrupt` for each session Blossom started, all at once, within the second the SDK gives; the sessions stay in OpenCode, not archived |
| `session/close` | Only for a session Blossom started: `POST /api/session/:id/interrupt`, then `PATCH /api/session/:id` with `archived: true`, then `session/closed` |

The rules of a new session, for `shell` with "commands" and for `shell` and `edit` with "every edit": `{action, resource: "*", effect: "ask"}`, then every rule of the default agent whose action matches, with that action, its resource, and `ask` in place of `allow`. Evaluated last, they give, for those actions, what the agent's own rules give, with nothing allowed that did not ask. They are computed once, for the default agent: if the user switches the session to another agent, these rules still apply over it for `shell` and `edit`.

With `main` today, the reply panel sends `session/prompt` from the toast of done and from detail, once the user turns on "Let Blossom act on the sessions of OpenCode" in Settings > Agents; the new session of the notch sends `session/new`, and no screen sends `session/close`. The capabilities are `start`, `prompt` and `cancel`. The core lets Blossom stop a session it started with `start` alone; `cancel` adds Stop and Interrupt to the steering form of every other OpenCode session, such as one started in OpenCode's terminal. The host cancels any session that works, also a turn started in OpenCode's terminal, and the SDK hands every cancel to the adapter with `cancelTurn`; a cancel of a prompt Blossom sent is interrupted once, by the signal of that prompt. A prompt to a session open in the terminal is accepted, as decision 3 of [acting.md](acting.md) says for OpenCode: it is never refused with `-32010`. With no service the adapter refuses with a plain error, which the host counts as refused; it never starts OpenCode.

## Scope

The adapter in `adapters/opencode`, written with the TypeScript SDK; how to run it in `adapters/opencode/README.md`. No protocol change.

## Out of scope

OpenCode 1.x. A plugin. Always for a permission. Several questions, a multiple choice or a custom answer from Blossom. The titles OpenCode generates. Archiving the sessions Blossom started when Blossom quits. Choosing the agent or the model of a new session. A worktree.

## Tasks

### The adapter

Built in `adapters/opencode`, with the commit scope `opencode`; its first commits used `adapter`.

- Done when the tests cover every row of the table with events written from the schemas, the registration file in its hostile forms, the stream with events split across chunks, broken, unknown and too large, a reply to a permission and to a question, a request withdrawn from the other side, a stream that ends, and a service that does not listen; and `bun run lint`, `build` and `test` pass.

## Not verified

Each of these needs OpenCode 2.x running with a provider. The checks are under "Checks by hand" in [`adapters/opencode/README.md`](../../adapters/opencode/README.md). The maintainer's trial of 3 December 2026 showed that acting on OpenCode works; it was not written down check by check, nor with which version of OpenCode, so each item below stays as it is until a check settles it.

1. That a terminal session of 2.4.3 registers the service where the source says, and that the stream carries the events of every client.
2. That a permission answered in Blossom withdraws the prompt of the terminal, and one answered in the terminal reaches the adapter as `permission.replied`.
3. That a failed turn ends with `session.execution.failed` and nothing after it.
4. What `resources` hold for the commands of a pipeline.
5. That the rules of a session Blossom starts ask before a command, and before an edit with "every edit", and keep a `deny` of the user's configuration, and that `location[directory]` reaches `GET /api/agent` as OpenCode's own client sends it; checks 15 to 17.
6. That the terminal shows a message sent to its session through the service, and its turn; check 18, and check 12 of [acting.md](acting.md#not-verified).
7. That the queue of Blossom leaves only once the turn ends, and that an interrupt in the terminal publishes `session.execution.interrupted`; checks 20 and 21.
8. That an interrupt through the service stops a turn the terminal started, which the terminal then shows as interrupted; check 22.
9. That with no service nothing starts OpenCode, and that an archived session keeps its messages and leaves the lists of the terminal; checks 23 and 24.
10. That the interrupts sent when the adapter's input ends reach the service before the adapter exits; check 25.
