# Phase 15: questions

## Goal

An agent asks the user a question and offers numbered options, and the user answers it from the notch, as the teaser's "Question" view shows: "Which database should I use?" with 1 Postgres, 2 SQLite, 3 Ask me later. Before it, Blossom knew only permission requests, see [concepts.md](concepts.md) and [requests.md](requests.md).

The research below was written before anything was built. Every choice it led to is listed under "Provisional decisions" in [README.md](README.md#provisional-decisions).

## What the research found

A statement marked *tested* was shown by a run, one marked *documented* comes from the documentation named next to it, and one marked *supposed* is inferred and was not seen.

### The Agent Client Protocol asks with a form, not with a permission

- ACP keeps `session/request_permission` for permissions: its options carry a kind, `allow_once`, `allow_always`, `reject_once` or `reject_always` (*documented*: [schema](https://agentclientprotocol.com/protocol/v1/schema.md), `PermissionOptionKind`). A question has no allow and no reject, so it does not fit there.
- Questions are **elicitation**, stable in ACP since 24 July 2026 (*documented*: [announcement](https://agentclientprotocol.com/announcements/elicitation-stabilized.md)). The agent sends the request `elicitation/create`, based on the elicitation of MCP, in one of two modes. Form mode carries a `message` and a `requestedSchema`, a flat object whose properties are primitive; URL mode sends the user to a page (*documented*: [elicitation](https://agentclientprotocol.com/protocol/v1/elicitation.md)).
- A single choice is a property `"type": "string"` with `oneOf`, a list of `{ "const", "title", "description" }`, or with `enum`, a list of values without titles. A multiple choice is a property `"type": "array"` (*documented*: schema, `StringPropertySchema`, `EnumOption`, `MultiSelectPropertySchema`).
- The request is scoped to a session with `sessionId`, optionally to a tool call with `toolCallId`, or to a request outside any session with `requestId` (*documented*: schema, `CreateElicitationRequest`).
- The client answers `accept` with `content`, an object of the values chosen, `decline` when the user refused, or `cancel` when the user dismissed it without choosing. The agent must handle `decline` and `cancel` (*documented*: elicitation, "Responses").
- The client advertises `clientCapabilities.elicitation.form` at initialization, and an agent must not use a mode the client did not advertise. A mode the client does not support is answered with the JSON-RPC error `-32602` (*documented*: elicitation, "Checking support").
- The client must identify the agent that asks, offer clear decline and cancel controls, and let the user review a form before sending it (*documented*: elicitation, "User interaction requirements").

So the shape Blossom follows is `elicitation/create` in form mode with one single choice. What Blossom takes from it and what it leaves is under "The protocol" below.

### Claude Code: a question can be answered from a hook

Read from the hooks reference at `code.claude.com/docs/en/hooks` and the Agent SDK page on user input, and tested on Claude Code 2.1.333 on 1 December 2026.

How it was tested. Every run used a temporary folder, a temporary home folder, the hooks passed with `--settings` and `--setting-sources ""`, and `ANTHROPIC_BASE_URL` pointing at a small server of the test on `127.0.0.1` that answered every model request with one call of `AskUserQuestion`, a question of three options, and then with the word `done`. No model was called, and nothing under `~/.claude` was read or written: the transcripts went to the temporary home folder. The hooks wrote their payload to a file and printed a decision kept in another. Headless runs used `claude -p` with its stream-json control protocol and `--permission-prompt-tool stdio`, which is what makes a `-p` run offer `AskUserQuestion` at all (*documented*: hooks, "Tools that require user interaction"); the program in the place of the permission host either never answered or denied at once. Interactive runs used `claude` in a pseudo-terminal opened by a script, with a configuration in the temporary home folder that skips the first-run screens, and keys written to that terminal.

The tool:

- `AskUserQuestion` asks one to four questions, each with a `question`, a short `header`, two to four `options` of `label` and `description`, and `multiSelect` (*documented*: hooks, "AskUserQuestion"; Agent SDK, "Limitations").
- Its input takes an optional `answers`: an object from the text of each question to the label chosen, labels joined by commas for a multiple choice. Claude does not set it; a hook or a program supplies it to answer (*documented*: hooks, "AskUserQuestion").
- It is not available to subagents (*documented*: Agent SDK, "Limitations").
- The terminal also offers its own text, "Type something" and "Chat about this" (*tested*: what the dialog drew).
- A user may set `askUserQuestionTimeout` so that an unanswered question closes by itself (*documented*: tools reference).

The hooks:

- `PreToolUse` fires for `AskUserQuestion` first, then `PermissionRequest` (*tested*, both headless and interactive: in a run whose `PreToolUse` hook slept eight seconds, `PermissionRequest` came when it ended).
- A `PermissionRequest` hook that answers `{"behavior": "allow", "updatedInput": {"questions": [...], "answers": {"Which database should I use?": "SQLite"}}}` answers the question: the tool result Claude read was `Your questions have been answered: "Which database should I use?"="SQLite". You can now continue with these answers in mind.` (*tested* headless and interactive). The hooks reference says the same of both events (*documented*: "PermissionRequest decision control" and "Tools that require user interaction").
- A `PreToolUse` hook that answers `permissionDecision: "allow"` with the same `updatedInput` answers it too (*tested* headless; *documented*).
- `allow` without `updatedInput` answers nothing: Claude Code went on waiting for the program in the place of the permission host, and the run was ended after 45 seconds (*tested*). The reference says that `allow` alone is not enough for this tool (*documented*).
- `deny` with a message: the tool result was that message, as an error (*tested*).
- A label that is not one of the options is taken as text the user typed, and the result reads `The user answered: ...` (*tested*). Blossom never sends one.
- The payload of `PermissionRequest` for the question carried `tool_name` and `tool_input` and no `permission_suggestions` (*tested*).
- The `tool_input` of the `PostToolUse` that follows carries `answers`, and so differs from the input of the `PermissionRequest` (*tested*).

The terminal and the hook, interactive:

- The question appears in the terminal at once, while the `PermissionRequest` hook is still running, and both can answer. When the hook allowed with an answer after eight seconds, the dialog closed and the terminal printed `Answered Claude's questions: · Which database should I use? → SQLite` and `Allowed by PermissionRequest hook` (*tested*).
- When the key `2` was written to the terminal four seconds into a hook that slept twenty, the question was answered with SQLite at once: `PostToolUse` and `PostToolBatch` fired in that second, and the hook was left running until its own end (*tested*). Its late output changed nothing that could be seen.
- When the `PermissionRequest` hook ended with nothing printed, after three seconds, the dialog stayed open, and a `permission_prompt` notification came three seconds later (*tested*). That it then takes an answer of the terminal is *supposed*: the run ended without one.
- A `permission_prompt` notification arrives about six seconds after a question left unanswered, as for a permission (*tested*).
- A `PreToolUse` hook that is held delays the question in the terminal: with one that slept eight seconds the dialog appeared only when it ended (*tested*).

So the adapter answers through `PermissionRequest`, the one hook it already holds, and never through `PreToolUse`. Holding `PreToolUse` would hide the question in the terminal for as long as Blossom waits; holding `PermissionRequest` leaves the terminal asking at the same time, so whichever the user uses first answers.

Not verified, because it needs the desktop app, an IDE extension or a real pointer: that the desktop app and the IDE extensions run the hook for a question the same way; what a question looks like in the panel to a user who answers it with a key; and a question asked through the Agent SDK by another program.

### Codex: only that it asks

Codex has a tool `request_user_input` that asks one to three short questions (*documented*: the app server, `tool/requestUserInput`). Its `PreToolUse` hook may rewrite the arguments of a local function tool with `updatedInput` (*documented*: Codex hooks, "Tool coverage" and "PreToolUse"), but nothing documents an argument that carries the answer: the answer comes from the client of the app server. So a hook can know that Codex asks, and *supposedly* cannot answer. The adapter already shows the session waiting at that `PreToolUse` (*supposed*, see [codex.md](codex.md)). Not built further, and not run against a real Codex.

### Gemini CLI: nothing

A hook of Gemini CLI can only refuse a tool call, before the policy runs, and nothing it returns answers a dialog (see [gemini.md](gemini.md), "A hook can only refuse, and too early"). Whether Gemini CLI has a tool that asks a question was not looked at. Nothing is built for it.

### Cursor CLI: nothing

The Cursor CLI has a tool that asks the user to pick among options, and it fires no hook at all (see [cursor.md](cursor.md), "A question has no hook"). Nothing is built for it.

### GitHub Copilot CLI: only that it asks

The tool `ask_user` of Copilot CLI asks a clarifying question, and the `notification` hook says when it shows one, with the type `elicitation_dialog` (*documented*: hooks reference). No hook output carries an answer (see [copilot.md](copilot.md), "Questions"). So the adapter shows the session needing you, and you answer in Copilot CLI. Not run against a real Copilot CLI.

### Antigravity CLI: only that it asks

Antigravity asks with its tool `ask_question`, multiple-choice questions, and `PreToolUse` runs before it like before any tool (*documented*: hooks page). No answer of a hook carries a choice (see [antigravity.md](antigravity.md), "Questions"). So the adapter shows the session needing you from that call until its next event, and you answer in Antigravity. Not run against a real Antigravity CLI.

### OpenCode: one question of one choice

The question tool of OpenCode 2 asks through a form, one field per question, which a client answers over the HTTP routes of its background service (see [opencode.md](opencode.md), "Questions"). A form of one question of one choice becomes `elicitation/create`, and the answer is replied to the service. Any other form makes the session need you.

### What can be answered from Blossom

| Agent | Blossom knows it asks | Blossom answers it |
|---|---|---|
| Claude Code, `AskUserQuestion` with one question and one choice | Yes | Yes, through `PermissionRequest` |
| Claude Code, several questions or a multiple choice | Yes: the session needs you | No: you answer in Claude Code |
| Claude Code, `ExitPlanMode` | Yes: the session needs you | No: you answer in Claude Code |
| Codex, `request_user_input` | Supposed: the session needs you | No |
| Gemini CLI | No | No |
| Cursor CLI | No | No |
| Copilot CLI, `ask_user` | Supposed, from its notification: the session needs you | No: you answer in Copilot CLI |
| Antigravity CLI, `ask_question` | Supposed, from the call of the tool: the session needs you | No: you answer in Antigravity |
| OpenCode, one question of one choice | Yes | Yes, through its background service |
| OpenCode, any other form | Yes: the session needs you | No: you answer in OpenCode |
| Any adapter of its own that sends `elicitation/create` | Yes | Yes |

## The question, as part of the product

The product specification is in [../product/notch.md](../product/notch.md) under Requests and its look in [../design/panels.md](../design/panels.md) under Request. In short:

- **Like a permission.** A question is a request: it raises the badge to amber, plays the cue of "needs you", opens the request panel by itself without taking the keyboard, waits in the same order as the permissions, is reached with `Tab`, is put off with later, is shown again from the ear, and ends the same ways: answered, withdrawn by its adapter, its session closed, or its adapter gone. Its session cannot be dismissed while it waits.
- **Not like a permission.** There is no allow and no reject: the options are the agent's own, and none of them is the safe one. So no option is primary and none is chosen by default; `↩` chooses nothing. Answering is not an approval: it taps nothing.
- **The panel.** The standard frame and the caption "Request 1 of N". A header with the agent's tile at 28, "<agent> asks" in secondary, the question at title size under it, wrapping, and the "Needs you" chip. Then one row per option, 32 tall, in the order the agent sent them, with the option's name and its keycap: `1` to `4`. The waiting strip and the footer of every request: "Keys answer only after you hover or click", `esc` later.
- **Focus.** It does not change. No key answers until the pointer has hovered the panel for the dwell or clicked in it, or the user chose the request from the command bar, and nothing answers during the pause after the shown request changes. A held key answers once.
- **What Blossom shows of the agent's text.** The question as one line, its breaks made spaces and what hides or reorders text dropped, cut to 240 characters; each name the same way, cut to 40, drawn on two lines at most. A question that is blank, has no option or more than four, two options with the same value or names that draw the same, or a blank name, is not shown: the agent is answered `cancel` at once and asks in its own interface.

## The protocol

`elicitation/create` of ACP, in form mode, as [../architecture/protocol.md](../architecture/protocol.md) describes. Blossom reads a request scoped to a session, with one property that is a single choice of one to four options, titled or not. It answers `accept` with that property set to the value of the option chosen, or `cancel`. It never answers `decline`: the panel has no control for it, and later keeps the question pending. Anything else it can read as an elicitation, another mode, a request scoped outside a session, several properties, a property of another kind, is answered `cancel` at once rather than with an error, because Blossom has no error responses yet; one it cannot read at all is skipped like any message it does not know. Blossom does not advertise the capability at initialization: its initialization carries no client capabilities, and every adapter it runs ships with it. `$/cancel_request` withdraws a question like a permission.

The TypeScript SDK sends one with `askQuestion`, whose promise resolves with the option chosen or with cancelled, like `requestPermission`.

## Scope

The question as a kind of request from the domain to the panel, its message in the protocol and the SDK, a question in the mock, and the Claude Code adapter answering a question of `AskUserQuestion` from Blossom.

## Out of scope

A multiple choice, the description of an option, URL mode, `decline`, and answering Codex or Gemini CLI. Each is a later addition: the core refuses what it cannot show, so the agent asks in its own interface. Several questions at once, text the user types and the plan of `ExitPlanMode` were added in phase 25, see [../decisions/questions.md](../decisions/questions.md) and [../decisions/content.md](../decisions/content.md).

## Tasks

### Research and specification

Done: this file, and the specification in the product and design documents.

### The question in the core, the mock and the panel

Done. What needs a real pointer or keyboard is in [checks.md](checks.md).

- Layers: domain, application, protocol, infrastructure, bridge, SDK, mock, macOS app.
- The domain has a question of one to four options, each with an identifier and a name, and refuses one it cannot show. The identifier of an option is shared by both kinds of request, so `ResolveRequest`, the outcome and the answer of the adapter host serve both. The pending request carries its kind, and the bridge passes it to the app.
- The adapter host reads `elicitation/create`, cleans the question and the names, answers `cancel` at once for one it cannot show, and remembers which property to answer.
- The mock asks "Which database should I use?" from its first session six seconds after it starts, with Postgres, SQLite and "Keep the JSON files", and goes on working with the answer.
- Done when: reducer tests cover a question that opens the panel, one answered with one of its options and not with another, its order next to a permission, and one cancelled by its session or its adapter; the adapter host has tests for the translation, the refusals and the answer it writes; the SDK has tests for what it sends and what it resolves; and a render of the panel with the mock shows the question.

### Claude Code answers a question

Done. Verified on Claude Code 2.1.333 on 1 December 2026 the way the research was, with the stand-in for the model, a temporary home folder and, in the place of Blossom, a program that launched the adapter, spoke the protocol to it and answered its question:

- Headless, with a copy of the settings without the test that skips headless runs: the adapter sent `elicitation/create` with the three labels as options `1` to `3`, the program answered `2` three seconds later, and the tool result Claude read was that the question had been answered with SQLite. The session went `requires_action`, `working`, `completed` and closed.
- Interactive, in a pseudo-terminal, with `adapters/claude/settings.json` as shipped: the program answered `1` four seconds after the question, and the terminal closed its dialog and printed `Answered Claude's questions: · Which database should I use? → Postgres` and `Allowed by PermissionRequest hook`.
- Interactive, with the key `2` written to the terminal while the program waited twenty seconds: the terminal answered SQLite, the adapter sent `$/cancel_request` for the question at the end of the batch, 20 milliseconds after the session worked again, and the late answer of the program changed nothing.

Not verified: the question in the real panel, answered with a real pointer and keyboard; check 15 of "Checks by hand" in `adapters/claude/README.md` does it.

- Layers: the Claude Code adapter.
- A `PermissionRequest` for `AskUserQuestion` with one question that is not a multiple choice, and options with a label each, raises a question, which the host refuses when it cannot show it, such as with more than four options; the answer allows the call with the input Claude Code sent plus `answers`, and anything else answers nothing, which leaves the terminal asking. Every other `AskUserQuestion` and `ExitPlanMode` stay as they were: the session needs you and you answer in Claude Code.
- A question is withdrawn like a permission. A question answered in the terminal fires `PostToolUse` with `answers` in its input, which does not match the request, and `PostToolBatch` withdraws it.
- Done when: tests cover the request, the answer, a question that is not raised, and a withdrawal, and a headless run against the stand-in for the model shows the answer of Blossom reaching Claude Code.
