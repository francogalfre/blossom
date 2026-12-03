# Phase 37: Codewhale adapter

## Goal

Codewhale, the coding agent of codewhale-hq and its program `codewhale`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, its subagents, the terminal it runs in, and when it waits for an approval or for an answer.

**State: built, from the documentation and the source, observing.** The adapter is in `adapters/codewhale`, connected with one click like the others, and was never run against a real Codewhale: nothing below is *tested*. Its approvals and questions are answered in Codewhale. What a run must show is in "Not verified" and in the checks of [../../adapters/codewhale/README.md](../../adapters/codewhale/README.md#checks-by-hand).

## How it was researched

Codewhale was not installed or run, and nothing under `~/.codewhale` or `~/.deepseek` was read. Its documentation and its source, open under MIT, were read at commit `fc6bdaacf6af887c9d37d2a9137e1c81af361da9` of [codewhale-hq/Codewhale](https://github.com/codewhale-hq/Codewhale), 2 December 2026: `docs/HOOKS.md`, `crates/config/src/hooks.rs`, `crates/engine/src/hooks/executor.rs`, `crates/tui/src/tui/ui/observer_hooks.rs`, `crates/runtime/src/config.rs`, `crates/config/src/config_migration.rs` and the schemas of the tools in `crates/engine/src/tools`. A statement marked *documented* is in `docs/HOOKS.md`; *in the source* is read in the code at that commit; *supposed* is an inference.

## Codewhale hooks

### The file

- Hooks are `[[hooks.hooks]]` of `~/.codewhale/config.toml`, each with `event` and `command`, and optionally `name`, `timeout_secs`, 30 by default, `background`, `continue_on_error` and `condition`; `[hooks]` holds `enabled`, the switch of every hook, `default_timeout_secs` and `working_dir` (*documented*).
- `default_timeout_secs`, when set, replaces the `timeout_secs` of every hook (*documented*). Blossom's entries set none.
- With no `[hooks]` table the configuration has no hooks and the switch is off; with one, `enabled` is true unless the file says otherwise (*in the source*: `hooks_config` falls back to the derived default, and `enabled` defaults to `true` when the table exists).
- A project may add `[[hooks]]` in `.codewhale/hooks.toml`, which loads only after workspace trust and an approval of the exact file, and cannot change `enabled` (*documented*). Blossom never touches it.
- `~/.deepseek/config.toml` is read only while `~/.codewhale/config.toml` does not exist, and copied there on the first launch (*in the source*: `default_config_path` and `migrate_config_if_needed`). Blossom ignores it; its README says to launch Codewhale once before connecting if it is still the only file.
- `CODEWHALE_HOME` moves the folder, and `CODEWHALE_CONFIG_PATH` the file (*in the source*). Blossom follows neither.

### How a command hook runs

- On Unix a hook runs as `sh -c <command>` in its own process group, with the environment of Codewhale and the `DEEPSEEK_*` variables of its event, the workspace as its folder, and a standard input that is always a pipe, closed after the payload or at once when the event has none (*in the source*: `build_shell_command` and `execute_sync_inner`). So `$PPID` of the shell is the process of Codewhale (*supposed* for every event, since some run in workers of the same process).
- With the experimental extension host on, the environment is cleared and rebuilt from an allowlist, `HOME`, `TERM` and the locale among it, before the variables of the event (*in the source*: `apply_to_command`). The variables of terminal programs then do not reach a hook.
- Only `message_submit`, `tool_call_before` and `shell_env` steer. `message_submit` replaces the text with `{"text": …}` and blocks with exit 2; `tool_call_before` reads `{"decision": "allow" | "deny" | "ask"}`, empty output is allow, exit 2 is a hard deny; `shell_env` adds `KEY=VALUE` lines to the environment of the next `exec_shell` (*documented*). Every other event observes, run by two workers that never hold the screen (*documented*).
- Hooks fire in the terminal interface; `codewhale exec` fires none unless `--hooks`, and then only `tool_call_before` and `shell_env`; the threads of the desktop app and web fire `tool_call_before`, `shell_env`, `tool_call_after` and `on_error`; the app server and ACP fire none (*documented*).

### What a hook receives

| Event | Variables (*documented*) | Standard input (*documented*, *in the source*) | The adapter reports |
|---|---|---|---|
| `message_submit` | session, workspace, model, mode, `DEEPSEEK_MESSAGE` cut at 5,000 bytes | The text whole, up to 32 KiB, not read | The session started if unknown, working, a new turn; the title, the folder, the terminal |
| `tool_call_before` | `DEEPSEEK_TOOL_NAME`, `DEEPSEEK_TOOL_CALL_ID`, `DEEPSEEK_TOOL_ARGS` cut at 10,000 bytes | None | Working; a step |
| `tool_call_after` | name, call, `DEEPSEEK_TOOL_SUCCESS`, the result | A receipt of a shell call only, not read | The step completed or failed |
| `waiting_for_user` | session, workspace | `from`, `to`, `reason`: `approval`, `user_input`, `goal_continuation` | Needs you on `approval` and `user_input` |
| `session_busy` | session, workspace | `from`, `to`, not read | Working |
| `subagent_spawn`, `subagent_complete` | session, workspace, `DEEPSEEK_MESSAGE` | `agent_id`, a preview, and `status` on completion | One subagent more or fewer |
| `turn_end` | session, workspace | `status`, usage, `error` | Failed on `failed`, else done |
| `session_idle` | session, workspace | `last_turn_status` | Ends a turn still open |
| `session_error` | session, workspace | `status`, `error`, not read | Failed |
| `session_end` | session, workspace | None | Closed |

`shell_env` is never installed: its output becomes the environment of the commands of the user. `session_start`, `mode_change`, `on_error` and `pre_compact` are not installed: they say nothing the others do not.

The tools whose step names a file are `read`, `edit` and `write`, and `read_file`, `edit_file` and `write_file`, all with `path` (*in the source*: their schemas); the shell tools `bash`, `Bash` and `exec_shell` take an optional `description`, "a few-word summary shown to the user beside the command" (*in the source*).

## How the context travels

The context is in variables, not in a document a hook could post as it came, and part of it is free text: a message, the arguments of a tool. Each hook passes every variable it sends to `curl` as one argument, `--data-urlencode "name=${VARIABLE-}"`, and its standard input, for the five events that have one, as `--data-urlencode "input@-"`. The shell expands each variable once inside double quotes and runs nothing it holds; `curl` takes the name up to the first `=` and encodes every byte after it. The body is `application/x-www-form-urlencoded`, which `listenForHooks` of the SDK now hands to the receiver as its fields; a JSON body reaches it as before. The adapter parses `arguments` and `input` as JSON, and takes nothing from them when they are not. The tests post values with quotes, line breaks, `$(…)`, backticks, `&event=` and ten thousand bytes through `sh`, `bash` and `zsh`, with `-u`, and check that each arrives as it was and that nothing ran.

Rejected: building JSON in the shell, which would need every value escaped by hand; a header per value, which a line break would end; `--variable` of `curl`, which needs `curl` 8.3 or later, newer than some releases of macOS 14 ship; encoding each value with `base64` or `od`, one more process and a format of Blossom's own.

## Decisions

- The hooks are `[[hooks.hooks]]` of `~/.codewhale/config.toml`, after the user's, with `enabled = true` under `[hooks]` when the file does not say it; a file whose `enabled` is `false` is left alone and its row says so. Disconnect takes the switch out with the last entry of Blossom's, and `[hooks]` when nothing else is under it. `--uninstall`, which reads no template, leaves `[hooks]` and `enabled = true`.
- Eleven events, each entry named `blossom-` and its event, with no `timeout_secs`, `background`, `continue_on_error` or `condition`.
- No approval or question is answered from the notch.
- A session starts with its `message_submit`; `session_end` and the end of the process close it.
- The tile shows initials on `#f2f2f0` with black, and is named "Codewhale", the spelling of the project: Simple Icons 16.39.0 has no mark of Codewhale.

## Not verified

1. That `$PPID` is the process of Codewhale on every event.
2. That `waiting_for_user` comes once the prompt is shown and `session_busy` once it is answered.
3. That `DEEPSEEK_TOOL_ARGS` is the input of the tool with the fields of its schema.
4. That `turn_end` comes after the last `tool_call_after` of its turn, and how often the two workers deliver events out of order.
5. That a file whose only content were Blossom's entries loads as one without hooks once Disconnect emptied it.
