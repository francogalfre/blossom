# Phase 26: Kimi Code adapter

## Goal

Kimi Code, the program `kimi` of Moonshot AI, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps and how many subagents run, and a session that needs you while Kimi Code waits for an approval or asks a question.

**State: built, from the documentation and the source.** The adapter is in `adapters/kimi`, connected with one click like the others, and was never run against a real Kimi Code: nothing below is *tested*. It is the first agent whose hooks Blossom writes in TOML, into a file of the user. What a run must show is in "Not verified" and in the checks of [../../adapters/kimi/README.md](../../adapters/kimi/README.md#checks-by-hand).

## How it was researched

Kimi Code was not installed or run, and nothing under `~/.kimi-code` was read. Kimi Code is open source under MIT, [MoonshotAI/kimi-code](https://github.com/MoonshotAI/kimi-code), a TypeScript tree. Everything below was read at commit `701c7d609785f220969d6a26e3bd2f6c011a3250` of 2 December 2026:

- the page [Hooks](https://moonshotai.github.io/kimi-code/en/customization/hooks), built from `docs/en/customization/hooks.md` of that commit and read whole on 2 December 2026, with the pages of configuration it links (`docs/en/configuration/config-files.md`, `overrides.md`) and of installation (`docs/en/guides/getting-started.md`), marked *documented*;
- the code that runs hooks, marked *source* with the file: `packages/agent-core-v2/src/features/externalHooks` (`configSection.ts`, `internal/runHook.ts`, `internal/matchHooks.ts`, `app/externalHooksRunnerService.ts`, `agent/agentExternalHooksService.ts`, `session/sessionExternalHooksService.ts`), the process in `os/backends/node-local/hostProcessService.ts`, the approval in `agent/toolApproval/toolApprovalService.ts`, the subagents in `session/subagent`, and the tools in `agent/tools`;
- the install script served at `https://code.kimi.com/kimi-code/install.sh`, read and not run.

The earlier Kimi CLI, written in Python and configured in `~/.kimi/config.toml`, is archived and not served. A statement marked *supposed* is an inference from the others.

## Kimi Code hooks

### The file

- Hooks are entries `[[hooks]]` of `~/.kimi-code/config.toml`, the one configuration file of the user, with the providers, the models and every setting (*documented*). There is no hooks file per project (*documented*). So Blossom adds its entries to the user's file, after theirs, with the edit of TOML of [../decisions/connecting.md](../decisions/connecting.md#files-in-toml-and-yaml).
- An entry allows four fields, `event`, `matcher`, a regular expression, `command` and `timeout`, from 1 to 600 seconds and 30 by default; "extra fields will cause the config file to fail to load" (*documented*; *source*: `HookDefSchema`, `.strict()`). Blossom's entries hold `event` and `command` alone, so every target of an event matches.
- Hooks with the same `command` for one event run once (*documented*; *source*: `runMatchedHooks`). Each command of Blossom names its event, so none collides with another of Blossom's.
- `KIMI_CODE_HOME` moves the folder (*documented*); Blossom writes the default one. Kimi Code writes the file itself when the user signs in and when managed models refresh (*documented*: config-files).
- A managed policy can turn hooks off by event or allow managed hooks only (*source*: `ExternalHooksRunnerService.load`).

### How a command hook runs

- With `shell: true` of Node, so `/bin/sh -c <command>`, in the folder of the session, with the environment of Kimi Code, in a process group of its own; the payload is written whole on standard input, which is then closed (*source*: `runHook.ts`, `hostProcessService.ts`). The shell's parent is the process of Kimi Code; that it is the `kimi` of the terminal is *supposed*.
- Nothing checks the variables a command names (*source*).
- Exit 0 allows; what it prints may be read as JSON, `hookSpecificOutput` with `permissionDecision: "deny"`, `additionalContext`, `updatedInput` or `updatedToolOutput`, and the text of a `UserPromptSubmit` hook goes into the context. Exit 2 blocks. Any other failure, a timeout included, is logged with one warning per session and allows (*documented*; *source*: `resultFromExitCode`). So every hook of Blossom prints nothing and exits 0.
- Only `PreToolUse`, `Stop` and `UserPromptSubmit` can block; `PostToolUse` is waited for; "all other events are observation-only events: they fire and forget" (*documented*).

### The payload

One JSON object in snake_case with `hook_event_name`, `session_id`, `session_title`, `client_type` and `cwd`, and the fields of the event (*documented*; *source*: `toHookInputData` turns the keys of the first level into snake_case).

| Event | Its fields (*source*: `agentExternalHooksService.ts` unless said) | The adapter reports |
|---|---|---|
| `UserPromptSubmit` | `prompt`, a list of parts such as `{"type": "text", "text": "…"}`, and `is_steer`; only for a prompt of the user | Working, the session started if it was unknown; the title, the folder |
| `PreToolUse` | `tool_name`, `tool_input`, `tool_call_id` | The tool in use; a step. `AskUserQuestion` needs you |
| `PostToolUse`, `PostToolUseFailure` | the same, with `tool_output`, its first 2000 characters, or `error` | The step of that `tool_call_id` completed or failed |
| `PermissionRequest`, `PermissionResult` | `agent_id`, `turn_id`, `tool_call_id`, `tool_name`, `action`, `display`, `tool_input`, and on the result `decision` (*source*: `toolApprovalService.ts`) | Needs you, then working again |
| `SubagentStart`, `SubagentStop` | `agent_name`, `prompt` or `response` (*source*: `sessionExternalHooksService.ts`) | One more subagent, one fewer |
| `Stop` | `turn_id`, `step`, `first_step_of_turn`, `finish_reason`, `usage`, `response_text`, `transcript_path`, `stop_hook_active`; only when a turn completed with nothing pending | Done, unless a subagent runs |
| `StopFailure` | `error_type`, `error_message` | Failed, or one fewer subagent |
| `Interrupt` | `turn_id`, `reason`; for a turn that was cancelled, in place of `Stop` | Done, or one fewer subagent |
| `SessionEnd` | `reason`, `exit` or `archive` (*documented*) | Closed |
| `SessionStart`, `TurnStarted`, `UserPromptQueued`, `SessionHeartbeat`, `TaskStarted`, `PreCompact`, `PostCompact`, `Notification` | | Not installed |

### Subagents

A subagent of Kimi Code is an agent of the same session: the hooks of every agent carry the identifier of the session and nothing else names the agent, except `agent_id` on the permission events (*source*: the service of hooks is one per agent, `contributeAgentService`, and reads the session from `ISessionContext`). A subagent's turn is started with the origin `system_trigger` named `subagent` and ends like any turn, so it runs `Stop`, `StopFailure` or `Interrupt` with the identifier of the session (*source*: `runAgentTurn.ts`, `notifyTurnEnded`). `SubagentStop` comes only when a subagent completes (*documented*).

So the adapter counts the subagents that run, from `SubagentStart` to `SubagentStop`, and while one runs it takes a `Stop` for the subagent's, and a `StopFailure` or an `Interrupt` for the end of one subagent that sends no `SubagentStop`. The tool calls of a subagent show as steps of the session.

### Permissions and questions

`PermissionRequest` runs "just before waiting for user approval" and `PermissionResult` "after approval completes" (*documented*); both are fired and forgotten. No hook output approves a call: `PreToolUse` can deny it or rewrite its input. So Blossom cannot answer a permission of Kimi Code; it shows that the session needs you between the two. A question is the tool `AskUserQuestion` (*source*: `askUserQuestionTool.ts`); that it waits for the user between its `PreToolUse` and its `PostToolUse` is *supposed*.

## Shape of the adapter

1. A process Blossom launches, listening on `~/Library/Application Support/Blossom/kimi/socket` with the rules of [../decisions/socket.md](../decisions/socket.md).
2. Twelve entries `[[hooks]]` in `~/.kimi-code/config.toml`, one for each of `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PermissionRequest`, `PermissionResult`, `SubagentStart`, `SubagentStop`, `Stop`, `StopFailure`, `Interrupt` and `SessionEnd`, each with `event` and `command` alone.
3. Each command is the one of the Grok Build adapter: it wraps the payload as `{"event":"<its event>","payload":<the payload>}`, runs `/usr/bin/curl -q`, sends all it writes to `/dev/null` and ends with `|| /usr/bin/true`. The command of `UserPromptSubmit` also finds the terminal of the session with `terminalCapture` and `terminalHeaders` of the SDK, as Claude Code's does. Each names `$HOME` and no other variable without a default.
4. The adapter keeps the session, the call, the title, the tool and the words of its step, the folder and the terminal; the rest is dropped at once.
5. The adapter never sends `elicitation/create` or `session/request_permission`.

## Decisions

Provisional, listed under "Kimi Code adapter" in the provisional decisions of [README.md](README.md):

1. Hooks, observing; no answer from the notch, since no hook can approve.
2. Blossom's entries go into the user's `~/.kimi-code/config.toml`, after theirs, edited by lines and checked by reading the result again. Disconnect gives the bytes back.
3. The whole payload, wrapped with the event the hook is installed on, so the event never comes from text the payload carries.
4. A `Stop` while a subagent runs is the subagent's; a `StopFailure` or an `Interrupt` while one runs ends one subagent.
5. `KIMI_CODE_HOME` is not followed. `kimi` is looked for in the `PATH`, the usual folders and `~/.kimi-code/bin`, where its install script puts it.
6. Identifier `kimi`, program `kimi`, commit scope `adapter`. The tile is named "Kimi Code", on `#f2f2f0` with the black mark `kimi` of Simple Icons 16.39.0.

## Not verified

The checks of [../../adapters/kimi/README.md](../../adapters/kimi/README.md#checks-by-hand) cover them, starting with the raw payloads of a logger.

1. The payload of every event, as the source builds it, and the prompt as a list of parts.
2. The process of a hook, and that it stays the same for a session.
3. When `PermissionRequest` and `PermissionResult` come, and what follows a declined prompt.
4. That a question waits between the `PreToolUse` and the `PostToolUse` of `AskUserQuestion`.
5. That the events of a subagent carry the identifier of the session, and in which order its `Stop` and its `SubagentStop` come.
6. What follows `esc`.
7. The names of the fields of the tools.
8. That Kimi Code loads a `config.toml` that Disconnect emptied of everything, when Blossom created it.
