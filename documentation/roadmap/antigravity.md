# Phase 20: Antigravity CLI adapter

## Goal

Antigravity CLI, the program `agy`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, and a session that needs you while Antigravity asks a question.

**State: built, from the documentation only.** The adapter is in `adapters/antigravity`, connected with one click like the others, and was never run against a real Antigravity CLI: nothing below is *tested*. What rests on the documentation alone and what is supposed is in "What was built", and what a run must show is in "Not verified" and in the checks of [../../adapters/antigravity/README.md](../../adapters/antigravity/README.md#checks-by-hand).

## How it was researched

Antigravity CLI was not installed or run, and nothing under `~/.gemini` was read. The pages read, on 2 December 2026, are those of <https://antigravity.google/docs>: [hooks](https://antigravity.google/docs/hooks/), [permissions](https://antigravity.google/docs/permissions/), [customization discovery](https://antigravity.google/docs/customization-discovery/), [getting started](https://antigravity.google/docs/getting-started/), [execution modes](https://antigravity.google/docs/cli/modes/), [conversations](https://antigravity.google/docs/cli/conversations/), [headless mode](https://antigravity.google/docs/cli/headless/) and [migrating from Gemini CLI](https://antigravity.google/docs/cli/gcli-migration/). The hooks page is one page for the app, the CLI and the IDE. Every payload in the tests of the adapter is written from the examples of that page.

## The hooks

### Where hooks come from

- `.agents/hooks.json` at the root of the project, the folder where `agy` starts; `~/.gemini/config/hooks.json`, the hooks of the user; and the `hooks.json` of an installed plugin. "Hooks in `~/.gemini/antigravity-cli/settings.json` aren't loaded."
- `~/.gemini/config/` is the personal folder of Antigravity, read by the app and the CLI alike, and by the IDE for hooks. It is not `~/.gemini/settings.json`, the file of Gemini CLI, which the Gemini CLI adapter writes; the two adapters write different files, with backups in different folders.
- `/hooks` in the TUI lists the hooks loaded. How the hooks of the user, of a project and of a plugin combine, and whether one name in two files is one hook, is not documented.

### The file

The keys of the root of `hooks.json` are names of hooks, not events. Each holds an optional `enabled`, `false` to turn the hook off, and its events. `PreToolUse` and `PostToolUse` hold groups of a `matcher`, a regular expression on the name of the tool where `""` and `"*"` match every tool, and `hooks`; `SessionStart`, `PreInvocation`, `PostInvocation` and `Stop` hold the handlers themselves, and ignore a matcher. A handler has `type`, only `"command"`, `command`, "the shell command to execute", and `timeout` in seconds, 30 by default.

So Blossom's hooks are one key, `blossom`, and the code that connects the other agents writes it with one more shape, see "Shape of the adapter".

### The events

| Event | When | Used |
|---|---|---|
| `SessionStart` | Once, "when a new conversation session starts, before the first model invocation" | Only to find the terminal; it starts nothing, since it may come before any prompt |
| `PreInvocation` | Before each call to the model | Starts the session and names it; a new turn after the end of one |
| `PostInvocation` | After each call to the model | No |
| `PreToolUse` | Before a tool runs | A step starts; `ask_question` needs you |
| `PostToolUse` | After a tool completes | The step ends, failed with an `error` |
| `Stop` | When the loop of the agent ends | The turn ends, failed on `ERROR` |

There is no event for a prompt sent, for a permission prompt, for a notification or for the end of a conversation.

### Input

Hooks read JSON on standard input, in camelCase. Every event carries `conversationId`, `workspacePaths`, `transcriptPath`, `artifactDirectoryPath`, `modelName`, `lastUserInput`, "the most recent user prompt in the conversation", `hookEventName` and `cwd`, "empty when the conversation has no workspace". `PreToolUse` adds `toolCall` with `id`, `name` and `args`, and `stepIdx`; `PostToolUse` the same and `error`; `PreInvocation` and `PostInvocation` add `invocationNum` and `initialNumSteps`; `Stop` adds `executionNum`, `terminationReason`, one of `NO_TOOL_CALL`, `MAX_INVOCATIONS`, `MAX_FORCED_INVOCATIONS`, `MAX_TOKEN_BUDGET_EXCEEDED`, `ERROR`, `USER_CANCELED`, `TERMINAL_STEP_TYPE`, `TERMINAL_CUSTOM_HOOK` and `INJECTED_RESPONSE`, `error`, `fullyIdle` and `continuationActive`.

The tools are named on the page with their arguments: `read_file`, `write_file`, `edit_file` with `Path`; `run_command` with `CommandLine` and `toolSummary`; `search_web`, `manage_task`, `schedule`, `call_mcp_tool` with `ServerName` and `ToolName`, `list_resources`, `read_resource`, `invoke_subagent`, `define_subagent`, `send_message`, `manage_subagents`, `ask_question` and `generate_image`, and tools of MCP servers named `mcp_<server>_<tool>` and of the browser starting with `browser_`.

### Output

A hook answers in JSON on standard output. `PreToolUse` answers a `decision`, "required": `allow`, "delegating to the next hook or default policy"; `auto_approve`, which "automatically approves the tool call when the default policy would otherwise prompt, while honoring explicit user-configured rules"; `deny`; `ask`; `force_ask`; and `deny_unless_prior_grant`; with `reason`, `overwrite` and `permissionOverrides`. `Stop` answers a `decision`, also "required", where `continue` keeps the agent going and anything else lets it stop. The page says nothing of an empty answer, of exit codes or of the environment of a hook.

### Permissions

Whether a call asks depends on the rules of `~/.gemini/antigravity-cli/settings.json`, on the mode, auto by default where the terminal sandbox exists, on whether a command runs inside that sandbox, and in auto mode on an evaluation of each command outside it. `PreToolUse` runs before every call and is not told what that decision will be, and no event fires while a prompt waits.

So no answer of a hook can stand for the user only where Antigravity was going to ask. A request raised on every call would ask about reads and commands Antigravity runs without asking; `auto_approve` sent for every call would approve what it was going to ask about. **The adapter answers nothing, shows no request and does not see a permission prompt**: the session shows working while Antigravity waits. Offering Allow and Reject would need an event for the prompt, or an input that says the call is about to ask.

### Questions

A question is a call of the tool `ask_question`, with `questions`, each with `question`, `options` and `is_multi_select`. Its `PreToolUse` makes the session need you until the next event; it is answered in Antigravity. Answering it from Blossom would need an answer of the hook that carries the choice, which `PreToolUse` does not have.

## Shape of the adapter

- A hooks adapter like those of [copilot.md](copilot.md), [cursor.md](cursor.md) and [gemini.md](gemini.md): the template `adapters/antigravity/hooks.json` holds `{"blossom": {...}}` with `SessionStart`, `PreToolUse` and `PostToolUse` under the matcher `"*"`, and `PreInvocation` and `Stop`. Each handler posts `{"event":"<its event>","payload":<the payload>}` to `~/Library/Application Support/Blossom/antigravity/socket` with the commands of the Copilot CLI hooks, and prints nothing.
- Connecting merges that key into `~/.gemini/config/hooks.json`, the file the user shares with Blossom, with the code of the other agents: a third shape, `Named` in `crates/infrastructure/src/connection/hooks/layout.rs`, whose events live under the member `blossom` of the root instead of `hooks`, and whose items are groups when they hold `hooks` and handlers when they do not. Everything else of the file, the other hooks first, is kept byte for byte; an emptied `blossom` is removed, so Disconnect gives the file back, and a file that held only Blossom's hook becomes `{}`.
- The session starts at the first `PreInvocation`, its title is the first line of its `lastUserInput`, and it closes when its process is gone, since no event ends it; sixty-four at most, as for the other adapters.
- Antigravity has no event of a prompt, and `PreInvocation` runs before every call to the model, about once a tool, so the hook of `SessionStart`, once a conversation, runs `terminalCapture` of the SDK and sends what it finds with `terminalHeaders`; see [../decisions/place.md](../decisions/place.md). The adapter keeps it, sixty-four conversations at most, until the first `PreInvocation` starts the session, and then places the session. A resumed conversation that fires no `SessionStart` is not placed, and `/bin/ps` or the variables may not reach a hook: neither the shell, nor the environment, nor a sandbox of a hook is documented.
- The tile is named "Antigravity CLI" on `#f2f2f0` with a black foreground, and shows initials: Simple Icons 16.39.0, the version of the catalog, has no mark of Antigravity.

## What was built

What holds only because the documentation says so, never seen in a run:

- The file `~/.gemini/config/hooks.json`, its keys as names of hooks, the two shapes of events, the matcher `"*"` for every tool, `type` and `command` of a handler.
- The events, the camelCase fields and the names and arguments of the tools above.
- Standard input carries the payload.

What is supposed, and what the adapter does so as not to break if it is wrong:

- An empty answer, with exit status 0, leaves a call to the rules of the user and lets the loop stop, though `decision` is "required". If Antigravity refuses it, every call and every stop warns or fails, which is why it is the first check.
- A hook can reach a Unix socket in `~/Library/Application Support`: whether hooks run in the terminal sandbox is not documented. If they cannot, nothing shows, and Antigravity runs as before.
- `$PPID` is the `agy` process for the whole conversation. If not, no process is watched, and a tile stays until it is dismissed.
- `PreInvocation` comes before the first call to the model, with the prompt of the turn in `lastUserInput`. If it comes without it, the session is named after its folder.
- The `PostToolUse` of `ask_question` comes after the answer. If it comes before, the session needs you only for an instant.
- A subagent runs the hooks with the `conversationId` of its parent, or with one of its own; in the second case it shows as a session of its own.
- A file of `{}` is read as one without hooks.

## Not verified

Each needs `agy` signed in. The checks of [../../adapters/antigravity/README.md](../../adapters/antigravity/README.md#checks-by-hand) cover them.

1. That an empty answer of `PreToolUse` and of `Stop` changes nothing.
2. Which shell runs `command`, and whether `$PPID` is the `agy` process for the whole conversation.
3. That a hook reaches the socket, inside or outside the terminal sandbox.
4. When `SessionStart` and `PreInvocation` come, and what `lastUserInput` holds in each.
5. What the hooks show around a permission prompt and a question.
6. What `Stop` carries after `esc`, and whether a subagent has a conversation of its own.
7. Whether the app and the IDE run the hooks of `~/.gemini/config/hooks.json`, and whether a file changed while `agy` runs is read again.
8. That the hook of `SessionStart` finds the terminal of the conversation, and whether a resumed conversation fires it.
8. That `agy` accepts `{}` as Disconnect may leave the file.
