# Phase 3: first real adapter

## Goal

Claude Code shows up in the notch, with no mock involved, and the user answers its permission requests from Blossom.

The owner chose Claude Code as the first agent.

## What the research found

A read-only study of the Claude Code documentation at `code.claude.com/docs`, on 30 November 2026. Everything here must be confirmed against the current documentation before it is built on: the hook payloads are not versioned and change between releases.

### Claude Code reports through hooks

Hooks are commands or HTTP calls Claude Code runs on its own events. Every hook receives `session_id`, `cwd`, `transcript_path`, `permission_mode` and `hook_event_name`. They fire in the terminal, the IDE extensions and the desktop app.

| Claude Code event | Meaning | Blossom today |
|---|---|---|
| `SessionStart` | A session began, resumed or was cleared | `session/started`, without folder, title or model |
| `SessionEnd` | The session closed | nothing |
| `UserPromptSubmit`, `PreToolUse`, `PostToolUse` | The agent is working; `PreToolUse` names the tool and its input | `session/update` working, without the activity |
| `Stop` | A turn finished. The session is still open. | `session/update` completed, which does not tell a finished turn from a finished session |
| `StopFailure` | A turn ended on an error | `session/update` failed, without the reason |
| `Notification` with `idle_prompt` or `agent_needs_input` | The agent waits for the user, with no permission involved | nothing |
| `PermissionRequest` | The agent asks before using a tool | `session/request_permission`, without the command or path being asked about |
| `SubagentStart`, `SubagentStop` | A subagent ran | nothing |

### A permission can be answered from outside

A `PermissionRequest` hook decides by printing a decision: allow or deny, and "always" by adding a permission rule for the session or for a settings file. It cannot allow what a deny rule blocks. If the hook does not answer in time, Claude Code shows its own dialog, so Blossom never leaves the agent stuck.

### What does not work

- The Agent SDK and headless mode only see sessions they start themselves.
- Transcript files are an internal format.
- A session that started before the adapter ran sends no `SessionStart`.

### Not confirmed

- Whether an HTTP hook may answer a `PermissionRequest`, or only a command hook may.
- The exact payload of `Stop`, `StopFailure`, `SessionEnd`, `Notification` and the subagent events.
- What the local dialog does when a permission hook times out.
- Whether hooks fire for sessions started with `claude -p`.
- The session identifiers the desktop app and the IDE extensions use.

## Shape of the adapter

1. The adapter is the long-lived process Blossom launches, like any other. It listens on a local socket.
2. Claude Code hooks send each event to that socket. Observation hooks are asynchronous, so they never slow the agent down.
3. The permission hook is synchronous: it waits for Blossom's answer and prints the decision. With no answer, the agent falls back to its own dialog.
4. The adapter translates events into protocol messages.
5. The user installs the hooks once, as a Claude Code plugin or as an entry in their Claude Code settings.

Prefer HTTP hooks if they can answer a permission. Otherwise use a command hook that only relays to the socket and prints what comes back.

## Scope

One adapter, in `adapters/claude`, written with the TypeScript SDK, and the protocol additions it needs. Start after phase 2 merges: both edit the protocol and the bridge.

## Out of scope

Any other agent. Starting or prompting sessions from Blossom. Reading transcript files. Subagents as sessions of their own.

## Tasks

### Confirm the unknowns

- Read the current hooks reference in full and settle every item under "Not confirmed" with a small experiment against a real Claude Code.
- Done when: this file states each answer, with the Claude Code version it was tested on.

### Protocol additions

Follow the recipe "A new message in the adapter protocol" in [../architecture/overview.md](../architecture/overview.md). Check the current Agent Client Protocol first and reuse its names. In order of need:

1. A status for "waiting for the user" that is not a permission, and a clear line between a finished turn and a finished session.
2. A message for a session that ended, with its reason.
3. The folder and the title of a session when it starts, and the session a subagent belongs to.
4. What a permission is about: the command or the path.
5. The current activity of a session, which live mode and the detail panel need. ACP has tool call updates; use them if they fit.
6. A reason when a turn fails.
7. A way for the adapter to withdraw a request that was answered in the terminal.

- Done when: each addition exists in `crates/protocol`, the SDK, the mock and [../architecture/protocol.md](../architecture/protocol.md), with reducer tests for the new states.

### The adapter

- A new workspace, `adapters/claude`, with its scope added to `commitlint.config.ts` and `CLAUDE.md`.
- It keeps one entry per `session_id`, tolerates events and fields it does not know, and clears a pending request when its hook times out or the user answers in the terminal.
- Done when: a real session shows the Claude Code tile; a prompt turns it to working and the end of the turn to done; closing the session removes it at once; a subagent adds no session and raises the count of its parent; several sessions at once stay separate; closing Blossom ends the adapter.

### Permissions

- Answering from Blossom allows or denies the tool in Claude Code. "Always allow" adds the rule for the session only, never to a settings file.
- Done when: allow, always allow and deny each have the effect they name in a real session; ignoring the request leaves Claude Code's own dialog working.

### Installing the hooks

- The simplest way for a user to install and remove the hooks, documented, and offered from first launch once phase 5 exists.
- Done when: a user with Claude Code installed gets from nothing to a tile in the notch by following the documentation.

## Decided by the owner

| Question | Decision |
|---|---|
| A turn finishes and Claude Code waits for the next prompt | The session is done: green. "Done" means the agent finished what was asked and it is the user's turn. A new prompt makes it working again. |
| The agent stops mid-task to ask something that is not a permission | The session needs you: amber, like a request. |
| The user closes a Claude Code session | It leaves the ear at once. A closed session has nothing left to act on. |
| "Always allow" | Adds the rule for the session only. Blossom never writes to the user's Claude Code settings. |
| Subagents | Never a session of their own. A subagent belongs to the session that started it: its work counts as that session working, its request is shown as that session's request and names the subagent, and peek shows how many are running. |
