# Phase 3: first real adapter

## Goal

Claude Code shows up in the notch, with no mock involved, and the user answers its permission requests from Blossom.

The owner chose Claude Code as the first agent.

## What the research found

Read from the Claude Code documentation at `code.claude.com/docs` and tested against Claude Code 2.1.332 on 30 November 2026. The tests were headless: `claude -p` in a temporary folder with hooks passed by `--settings`, and, for what needs several prompts or a program that answers permissions, `claude -p` driven through its stream-json control protocol. Nothing was driven through the interactive terminal. Hook payloads are not versioned and change between releases: check them again before building on a later version.

A statement marked *tested* was shown by a run. One marked *documented* comes only from the documentation.

### Claude Code reports through hooks

Hooks are commands or HTTP calls Claude Code runs on its own events. The documentation says they fire the same way in the terminal, the IDE extensions and the desktop app.

Every payload carried `session_id`, `cwd`, `transcript_path` and `hook_event_name`; `transcript_path` may name a file that does not exist. `permission_mode` is missing from `SessionStart`, `SessionEnd`, `Notification`, `SubagentStart` and `StopFailure` (*tested*).

The meanings below are tested unless a row says otherwise. The last column is the plan for the adapter, in words: the protocol additions below give the messages their names.

| Claude Code event | Meaning | The adapter reports |
|---|---|---|
| `SessionStart` | A session began, resumed, was cleared or was compacted; `source` says which | A session started, once per `session_id` |
| `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch` | The agent is working. `PreToolUse` names the tool and its input | The session is working |
| `PreToolUse` for `AskUserQuestion`, or for `ExitPlanMode` (*documented*) | The agent asks something that is not a permission | The session waits for the user |
| `PermissionRequest` | The agent asks before using a tool | A permission request, except for `AskUserQuestion` and `ExitPlanMode` |
| `Stop` | A turn finished. The session is still open | The session is done, unless `background_tasks` lists a subagent still running |
| `StopFailure` | A turn ended on an error from the API; `error` names it | The session failed |
| `SubagentStart`, `SubagentStop` | A subagent ran inside the session. `/compact` fires a `SubagentStop` with an empty `agent_type`, which is not a subagent of the user | No session of its own: the session is working, unless `agent_type` is empty or missing. How many are running waits for peek |
| `Notification` | `permission_prompt` when a permission dialog has waited about six seconds; `idle_prompt` about a minute after a turn ended with nothing typed (*documented*) | `permission_prompt`: the session waits for the user; it is the only sign of a network prompt of the sandbox (*documented*). `idle_prompt`: a session that did not fail is done; it may be the only sign after an interrupted turn (not verified, see below) |
| `SessionEnd` | The session closed; `reason` says why | The session closed |

What a session identifier means (*tested*):

- `/clear` ends the session with `SessionEnd`, reason `clear`, and starts another with a new `session_id`.
- `/compact` and `--continue` keep the `session_id` and fire `SessionStart` again, with `source` `compact` or `resume`. So `SessionStart` alone does not mean a new session.
- A hook that fires inside a subagent carries the `session_id` of the session that started it, plus `agent_id` and `agent_type`. A subagent has no session identifier of its own.

What `Stop` does not cover:

- It does not fire when the user interrupts a turn, and no other event does (*documented*). A permission denied with `interrupt` ended the turn with neither `Stop` nor `StopFailure` (*tested*).
- It fires while a background subagent is still running, with that subagent listed in `background_tasks`. The session then starts a turn by itself when the subagent reports back, with a `UserPromptSubmit` whose prompt is a task notification, and stops again (*tested*).
- With `claude -p`, `SessionEnd` follows `Stop` within milliseconds, with reason `other` (*tested*).

### A permission can be answered from outside

A `PermissionRequest` hook decides by returning a decision: allow, or deny with a message for the agent (*tested*). It cannot allow what a deny rule blocks (*documented*).

- The payload has `tool_name`, `tool_input` and `permission_suggestions`. It has no `tool_use_id`; the `PreToolUse` that precedes it carries one for the same tool and input (*tested*).
- "Always allow" is the decision allow with `updatedPermissions`. Returning the `addRules` entry of `permission_suggestions` with its `destination` changed to `session` adds the rule in memory: the same command ran again without asking, also inside a subagent, and no file was written. Returned unchanged, the entry keeps its destination `localSettings` and Claude Code writes `.claude/settings.local.json` in the project (*tested*). The adapter always sends `session`.
- A suggested rule is the exact command. A different command asks again (*tested*).
- `permission_suggestions` can be empty or hold no `addRules` entry: for a file created in the project it only suggested adding the folder and changing the mode of the session (*tested*). What "always allow" means then is not decided.
- After a permission is denied, neither `PostToolUse` nor `PostToolUseFailure` fires for that tool. `PostToolBatch` does (*tested*).
- `PermissionRequest` also fires for `AskUserQuestion` (*tested*, with a program answering permissions; plain `claude -p` does not offer that tool) and for `ExitPlanMode` (*documented*). Allowing those needs the answers in `updatedInput` (*documented*), so Blossom leaves them to Claude Code.
- No `PermissionRequest` fired in auto mode: Claude Code decided by itself (*tested* with one command). Nor does one fire when a rule or the mode already settles the call; what auto mode refuses fires `PermissionDenied` instead (*documented*). A user whose default mode is auto rarely sees a request in Blossom.
- When a program runs Claude Code and answers permissions itself, the request to that program and the hooks start at the same instant and the first answer wins. The documentation says the desktop app and the VS Code extension work that way. When the program answered first, the hook was left running, and its HTTP request open, until the session ended (*tested* with the control protocol of `claude -p`). A request shown in Blossom can therefore already be answered elsewhere: the adapter withdraws it when a later event of the session shows the tool ran or the turn moved on.
- A hook that reaches its `timeout` is cancelled and counts as no decision; Claude Code closes the connection of an HTTP hook at that moment (*tested* with three seconds). The default is ten minutes (*documented*). In `claude -p`, with nothing else to answer, the call was then denied (*tested*). What the dialog of the terminal does is not verified, see below.

### What does not work

- The Agent SDK and headless mode only see sessions they start themselves (*documented*).
- Transcript files are an internal format (*documented*).
- Nothing replays `SessionStart`. A refused call does not stop the session (*tested*), so a session that started while nothing listened on the port is expected to send its later events, and the adapter starts a session from whichever event it sees first. The documentation says a running session also picks up hooks added to a settings file later, while a plugin needs a restart or `/reload-plugins` (*documented*, not verified, see below).
- A managed policy can keep the hooks from running: `allowManagedHooksOnly`, or an `allowedHttpHookUrls` list without the address of the adapter (*documented*).

### Confirmed

Tested on Claude Code 2.1.332, unless a row says *documented*.

| Question | Answer |
|---|---|
| May an HTTP hook answer a `PermissionRequest`? | Yes. Allow, allow with a session rule, deny with a message, and deny with `interrupt` all took effect. The body of the request is the JSON a command hook reads. Nothing in the headers names the session; a header can carry a value from the environment of Claude Code when the hook lists it in `allowedEnvVars`. |
| Do HTTP hooks run in the background? | No. `async` only exists for command hooks; on an HTTP hook it is ignored and Claude Code waits for the response. The adapter must answer an observation at once. |
| Which events take an HTTP hook? | All the ones above except `SessionStart`, which takes a command hook (*documented*). |
| What happens when nothing listens on the port? | The connection is refused within milliseconds, the hook counts as a non-blocking error and the session goes on. Whether the terminal shows a notice for it is not verified. |
| The payload of `Stop` | The common fields, `permission_mode`, `stop_hook_active`, `last_assistant_message`, `background_tasks` and `session_crons`. |
| The payload of `StopFailure` | The common fields, `error` and `last_assistant_message`. `error` was `model_not_found`; the documentation lists `rate_limit`, `authentication_failed`, `billing_error`, `invalid_request`, `server_error`, `max_output_tokens` and `unknown` among others. |
| The payload of `SessionEnd` | The common fields and `reason`: `other` for every headless exit, `clear` after `/clear`. The documentation adds `resume`, `logout` and `prompt_input_exit`. |
| The payload of `Notification` | The common fields, `message` and `notification_type`. `permission_prompt` arrived six seconds after an unanswered request and not at all when it was answered in two. |
| The payload of the subagent events | `SubagentStart`: the common fields, `agent_id` and `agent_type`. `SubagentStop` adds `agent_transcript_path`, `last_assistant_message` and `background_tasks`. |
| Do hooks fire for `claude -p`? | Yes, from settings files and from `--settings`. A prompt with no tool fired `SessionStart`, `UserPromptSubmit`, `Stop` and `SessionEnd`, in that order. `PermissionRequest` fires too in the default mode, and a hook that allows is obeyed. |
| A `StopFailure` command hook | Claude Code sent it `SIGTERM` within milliseconds in `claude -p`, before it could do its work. An HTTP hook for the same event was delivered. |

Most payloads also carry `prompt_id` and `effort`, which the adapter does not need.

For installing the hooks (*documented*):

- The same hook in a plugin and in a settings file runs twice, so the adapter is installed one way only.
- The hooks of `SessionEnd` share a second and a half.
- An HTTP hook gets no environment. Only a command hook can tell the terminal from the desktop app, through `CLAUDE_CODE_ENTRYPOINT`.

### Not verified

Two of the questions the research left open are still open: what the dialog of the terminal does around a permission hook, and the session identifiers of the desktop app and the IDE extensions. So are four things the tests raised. Each needs an interactive session or another app.

The checks use a temporary folder and `--settings`, never the user's own settings, and need `jq`. Prepare them once, in one terminal:

```sh
T=$(mktemp -d) && cd "$T" && echo "$T"
jq -n --arg log "$T/events.jsonl" '{hooks: (["SessionStart", "UserPromptSubmit", "PreToolUse", "PermissionRequest", "PostToolUse", "PostToolBatch", "Notification", "Stop", "StopFailure", "SessionEnd"] | map({(.): [{hooks: [{type: "command", command: ("jq -c \". + {logged_at: (now | todate)}\" >> " + $log)}]}]}) | add)}' > observe.json
```

Unless a check says otherwise, start a session in that folder with `claude --settings "$T/observe.json" --setting-sources project,local --permission-mode default --model haiku`, accept the trust dialog, and read `events.jsonl` afterwards. Every line is one payload with the time it was logged. Delete the folder when done.

**What the dialog of the terminal does while a permission hook is running, and when the hook times out.** The documentation only describes the race for a program that answers permissions itself.

1. Add a slow hook that allows after twenty seconds: `jq '.hooks.PermissionRequest[0].hooks += [{type: "command", command: "cat > /dev/null; sleep 20; echo \"{\\\"hookSpecificOutput\\\":{\\\"hookEventName\\\":\\\"PermissionRequest\\\",\\\"decision\\\":{\\\"behavior\\\":\\\"allow\\\"}}}\"", timeout: 60}]' observe.json > slow.json`, and start the session with `slow.json` instead of `observe.json`.
2. Ask for `run the bash command touch first.txt`. Note whether the dialog appears at once or only after twenty seconds. If it appears at once, choose the plain yes and note whether the file exists right away.
3. Ask for `run the bash command touch second.txt` and do not answer. Note what happens at twenty seconds: whether the dialog closes by itself and the file exists.
4. Change `timeout` to `5` in `slow.json`, start again, ask once more and do not answer. Note what the dialog does at five seconds and whether it still takes an answer.

**Whether an interrupted turn says anything, and when `idle_prompt` arrives.** Ask for `count from 1 to 300, one number per line` and press `esc` halfway. Note whether a `Stop` is logged. Wait ninety seconds without typing and note whether a `Notification` with `idle_prompt` is logged, and how long after the event before it.

**Whether a running session picks up hooks installed after it started.** Run `mkdir -p .claude && echo '{}' > .claude/settings.json` in the folder, so the file exists before the session does. Start `claude --setting-sources project,local --model haiku`, with no `--settings`, and send a prompt. From another terminal run `cp <folder>/observe.json <folder>/.claude/settings.json`, with the folder the first command printed. Send a second prompt. Note whether the log shows `UserPromptSubmit` and `Stop` for a `session_id` that never logged a `SessionStart`.

**The session identifiers of the desktop app and the IDE extensions.** The documentation says both share the conversation history of the terminal, which implies the same identifiers. Run `mkdir -p .claude && cp observe.json .claude/settings.json` in the folder, open the folder in the desktop app and in the IDE extension, and send a prompt in each. Then run `claude --resume <session_id>` in a terminal in that folder with a `session_id` from the log: it should continue that conversation. In the default permission mode, ask each for a command that needs permission and note whether `PermissionRequest` is logged; in auto mode it is not, whatever the app.

**Whether the terminal shows a notice for every event while nothing listens on the port.** Add a hook nothing answers: `jq '.hooks.PreToolUse[0].hooks += [{type: "http", url: "http://127.0.0.1:9/"}]' observe.json > refused.json`. Start the session with `refused.json`, ask for `run the bash command ls`, and look for a hook error in the terminal.

**Whether `StopFailure` reaches a command hook in the terminal.** No check: the adapter uses an HTTP hook for it.

## Shape of the adapter

1. The adapter is the long-lived process Blossom launches, like any other. It listens on a local port, on the loopback interface only.
2. Claude Code sends each event to that port with an HTTP hook. An HTTP hook always makes Claude Code wait, so the adapter answers an observation at once, with an empty response.
3. `SessionStart` takes no HTTP hook. A command hook posts its payload to the same port with `curl`, and Claude Code waits for it, so the payload cannot arrive after a later event.
4. The permission hook is the same HTTP call, held open: the adapter answers it with the decision when Blossom answers. An empty response, or the timeout of the hook, means no decision. The dialog of the terminal is expected to decide then; that is not verified, see above.
5. The adapter translates events into protocol messages.
6. The user installs the hooks once, as a Claude Code plugin or as an entry in their Claude Code settings.

HTTP hooks were preferred if they could answer a permission, and the test showed they can.

## Scope

One adapter, in `adapters/claude`, written with the TypeScript SDK, and the protocol additions it needs. Start after phase 2 merges: both edit the protocol and the bridge.

## Out of scope

Any other agent. Starting or prompting sessions from Blossom. Reading transcript files. Subagents as sessions of their own.

## Tasks

### Confirm the unknowns

Done as far as a headless session can show. The answers are under "Confirmed" above. Two of the questions, and what the tests raised, need an interactive session or another app: they are under "Not verified", with a check to run by hand where one is needed.

- Read the current hooks reference in full and settle every item that was not confirmed with a small experiment against a real Claude Code.
- Done when: this file states each answer, with the Claude Code version it was tested on, or says that it is not verified and how to check it.

### Protocol additions

Built, following the recipe "A new message in the adapter protocol" in [../architecture/overview.md](../architecture/overview.md) and the names of the Agent Client Protocol. Only what something uses now was added, and nothing existing changed, so the protocol version stays `1`. The messages are described in [../architecture/protocol.md](../architecture/protocol.md).

1. The status `requires_action`: a session that waits for the user without a request. It needs you and it is not finished.
2. `session/closed`: a session the user ended in the agent's own interface. It leaves the notch at once and its pending requests are answered `cancelled`. It carries no reason: the host does the same whatever the reason.
3. `$/cancel_request`: the adapter withdraws a request that was answered in the terminal, and the host answers it `cancelled`.

Two conventions, with no new field:

- `completed` is the end of a turn: the agent finished what it was asked and it is the user's turn. The session stays open until `session/closed`.
- `toolCall.title` says what a permission is about, in the agent's own words, with the command or the path in it. It is the one text the request panel shows.

Not built yet, on purpose:

- The folder and the title of a session and its current activity wait for the phases that show them: peek, live and detail, in [modes.md](modes.md). Nothing renders them today.
- A reason when a turn fails has nothing to show it.
- A subagent needs no message, because it is never a session: its work is reported as its session working and its request as a request of its session, with the subagent named in `toolCall.title`.
- How many subagents a session is running waits for peek, which shows it.

- Done when: each addition exists in `crates/protocol`, the SDK, the mock and [../architecture/protocol.md](../architecture/protocol.md), with reducer tests for the new states.

### The adapter

Built in `adapters/claude`, a workspace with the commit scope `claude`. It reports sessions and their status. Requests are the next task.

- The process listens on `127.0.0.1`, port `47821`, and answers every hook at once with an empty response. Then it translates the payload. When it cannot take the port it says so on standard error and exits with a failure.
- A request with an `Origin` header, or whose content type is not `application/json`, is answered `403` and translates nothing. A web page can post to `127.0.0.1`, but it cannot leave out the first nor send the second. The HTTP hooks of Claude Code send that content type and no `Origin`, and the `curl` of `SessionStart` does the same.
- `adapters/claude/settings.json` is a Claude Code settings file that holds only the hooks: an HTTP hook per event, with a timeout of five seconds, and for `SessionStart` a command hook that posts the payload with `curl`. `claude --settings` takes it as it is. The hook of `SessionEnd` sets no timeout: one would raise the time that every `SessionEnd` hook of the user shares (*documented*).
- The adapter keeps one entry per `session_id`: the last status it reported and, while a question is open, the thread that asked it. It reports a status only when it changes.
- It reads `session_id`, `hook_event_name`, `tool_name`, `notification_type`, `agent_id`, `agent_type` and `background_tasks`. A payload without the first two is dropped. Every other field is ignored. An event it does not know changes no status; like any other, it starts a session the adapter did not know.

| Claude Code event | The adapter sends |
|---|---|
| Any event but `SessionEnd`, with a `session_id` it does not know | `session/started`, before anything else. A started session is working |
| `SessionStart` | Nothing more |
| `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `SubagentStart`, `SubagentStop` | `working` |
| `PreToolUse` for `AskUserQuestion` or `ExitPlanMode` | `requires_action`. While that question is open, the tool, subagent and stop events of the other threads of the session send nothing. A thread is the session itself or one subagent, told apart by `agent_id` |
| `SubagentStart` or `SubagentStop` with an empty or missing `agent_type` | Nothing. It is an agent of Claude Code itself, such as the one that compacts, and no `Stop` follows it |
| `Stop` | `completed`, or `working` while `background_tasks` lists a subagent with the status `running` |
| `StopFailure` | `failed` |
| `Notification` | `requires_action` for `permission_prompt` and `elicitation_dialog`. `completed` for `idle_prompt` unless the session failed: Claude Code waits at its prompt, which also ends a wait. Nothing for any other |
| `SessionEnd` | `session/closed`, and the entry is forgotten. Nothing for a session it does not know |

A `requires_action` that came from a `Notification` names no thread. Unless a question is open as well, the next prompt, tool, subagent or stop event of the session ends it, also one of a subagent that works while the dialog is still open.

Verified on Claude Code 2.1.333 on 30 November 2026, with headless runs in a temporary folder, the hooks passed by `--settings`, and a program in the place of Blossom that printed what the adapter wrote:

- `claude --init-only`: `session/started`, then `session/closed`.
- A prompt with no tool: `session/started`, `completed` when the turn ended, `session/closed` when the process exited.
- Two `claude -p` at once, one of them with a tool: two session identifiers, each with its own `completed` and its own `session/closed`.
- A subagent that outlived the turn: one `session/started`. The `Stop` that listed the running subagent sent nothing, and `completed` came once, after the turn the session started by itself.
- A subagent that ended before the turn did: one `session/started`. `Stop` listed no running subagent, so the adapter sent `completed`. The turn the session starts by itself came 24 milliseconds later and sent `working`, and its `Stop` sent `completed` again. A quick subagent therefore finishes its session twice.
- Closing the standard input of the adapter ended the process and freed the port. So did terminating the app that had launched it.
- A second adapter, started while the first held the port, logged the failure and exited with code 1.

Not verified against a real session, because each needs an interactive one: `AskUserQuestion`, `ExitPlanMode`, every `Notification`, `/compact` and an interrupted turn. The tests in `adapters/claude/tests` cover how they are translated, with payloads shaped like the captured ones. Two things were added after those runs. The open question that outlives the events of other threads has a test and no real run. The `403` was checked with `curl`, where a request with an `Origin` or another content type got `403`, and with one more `claude --init-only` on 2.1.333, where the `curl` of `SessionStart` and the HTTP hook of `SessionEnd` both got through. What the notch draws was not looked at either: the tile and its badge are left to check by eye.

- Done when: a real session shows the Claude Code tile; a prompt turns it to working and the end of the turn to done; closing the session removes it at once; a subagent adds no session; several sessions at once stay separate; closing Blossom ends the adapter.

### Permissions

- Answering from Blossom allows or denies the tool in Claude Code. "Always allow" adds the rule for the session only, never to a settings file.
- The adapter clears a pending request when its hook times out or the user answers in the terminal.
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
