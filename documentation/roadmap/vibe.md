# Phase 27: Mistral Vibe adapter

## Goal

Mistral Vibe, the program `vibe` of Mistral AI, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps and how many subagents run, and a session that needs you while Vibe waits for an approval or asks a question.

**State: built, from the documentation and the source.** The adapter is in `adapters/vibe`, connected with one click like the others, and was never run against a real Vibe: nothing below is *tested*. Its hooks are entries in TOML of a file of the user, as for Kimi Code. What a run must show is in "Not verified" and in the checks of [../../adapters/vibe/README.md](../../adapters/vibe/README.md#checks-by-hand).

## How it was researched

Vibe was not installed or run, and nothing under `~/.vibe` was read. Vibe is open source under Apache-2.0, [mistralai/mistral-vibe](https://github.com/mistralai/mistral-vibe): a terminal program in Rust, `vibe`, over an app server in Python. Everything below was read:

- on the page [Hooks](https://docs.mistral.ai/vibe/code/cli/hooks), read whole on 2 December 2026, marked *documented*;
- in the source at commit `4f1f29beb9586757b1015728913f842bfb1f9def` of 1 December 2026, marked *source* with the file: the loading of hooks files in `vibe/core/hooks` (`config.py`, `models.py`, `edit.py`), the running of a command and the payloads in `harness/runtimes/python/python/mistralai_vibe_local_harness/vibe/_foreign_hooks.py`, `_hook_matcher.py` and `_local_actions.py`, the hooks the app server fires itself in `vibe/app_server/_host_hooks.py`, the tools in the snapshot of the built-in tools of `harness/core`, and the decision `docs/adr/0016-rust-cli-delivery-surface.md`.

A statement marked *supposed* is an inference from the others.

## Vibe hooks

### The file

- Hooks are entries `[[hooks]]` of `./.vibe/hooks.toml`, read first and only in a trusted folder, and of `~/.vibe/hooks.toml`, read second (*documented*). Blossom adds its entries to the file of the home folder, after the user's, with the edit of TOML of [../decisions/connecting.md](../decisions/connecting.md#files-in-toml-and-yaml), and never touches a project's.
- An entry has `name`, `type` and `command`, and may have `match`, a glob or a regular expression after `re:`, `timeout`, 60 seconds by default, `strict` and `description` (*documented*; *source*: `HookConfig`). Unknown keys are ignored (*source*: the model is not strict when loading). Blossom's entries hold `name`, `type` and `command`.
- A name loaded once is refused the second time, with an issue shown (*source*: `load_hooks_from_fs`); the project's entry wins over the user's (*documented*). Blossom's names are `blossom-` and the type, one per type.
- The command `/hooks` of Vibe edits `~/.vibe/hooks.toml` in place, one entry at a time, by lines (*source*: `edit.py`), so it leaves Blossom's entries as they are unless the user edits one.
- `VIBE_HOME` moves the folder (*source*: the decision 0016 names `$VIBE_HOME/.env`; that the hooks file moves with it is *supposed*). Blossom writes the default one.

### How a command hook runs

- With `asyncio.create_subprocess_shell`, so `/bin/sh -c <command>`, in the folder of the session, with the environment of the app server, in a session and process group of its own that is killed when the hook exits; the payload is written whole on standard input, which is then closed (*source*: `_run_command`, `_spawn_hook_command`). The app server is a process the terminal program `vibe` starts and talks to over its standard streams (*source*: the decision 0016), so it is the parent of the shell; that it lives exactly as long as the session's `vibe` is *supposed*.
- Exit 0 with nothing printed passes; exit 0 with a JSON object is an answer, with `decision` `allow` or `deny`; any other output, an exit status other than 0, a timeout or a failure to start is a failure of the hook, a warning unless `strict` (*documented*). So every hook of Blossom prints nothing, exits 0, and is not `strict`.
- `notification` and `session_end` run in the background and their output is ignored; when Vibe quits it waits two seconds in all for those still running (*documented*; *source*: `CLOSE_GRACE_S`).

### The payload

One JSON object with `session_id`, `parent_session_id`, `transcript_path`, `cwd` and `hook_event_name`, and the fields of the type (*documented*; *source*: `_base_payload`).

| Type | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `pre_agent` | `agent_name`, `turn_id`, `prompt`, the text typed | Working, the session started if it was unknown; the title, the folder. From a subagent, one more subagent |
| `pre_tool` | `tool_name`, the full name such as `file_system.bash`, `tool_call_id`, `tool_input`; before the permission prompt | The tool in use; a step |
| `post_tool` | the same, with `tool_status` `success` or `failure`, `tool_output`, `tool_output_text`, `tool_error`; only when the tool ran | The step of that `tool_call_id` completed or failed |
| `pre_llm` | `agent_name`, `turn_id`, `model`; before each call to the model | Working again after an approval or a question |
| `notification` | `notification_type`, `message`, `agent_name`, and `tool_name` for an approval | `approval_requested` and `question_asked`: needs you; `turn_completed`: done; `turn_failed`: failed |
| `post_agent` | `agent_name`, `turn_id`, `response_text`; after every turn without pending tool calls, of the main agent and of subagents | From a subagent, one fewer subagent |
| `session_end` | `reason`, `exit`, `clear` or `other` | Closed |
| `post_llm`, `session_start` | | Not installed |

- `turn_completed` and `turn_failed` are sent for the main agent only, and nothing is sent when the user interrupts the agent (*documented*; *source*: `turn_notification`). An interrupted turn stays working in Blossom until the next prompt, the end of the session or the death of its process.
- Vibe gives `read_file` and `write_file` to a hook with `file_path`, the name of the tools of its earlier runtime, and `edit` takes `file_path` (*source*: `_AUTHOR_ARGUMENTS` and the snapshot of the tools). `bash` has `command` and no description, so its step is a label.

### Subagents

A subagent runs as a session of its own: its hooks carry its own `session_id` and its parent's as `parent_session_id` (*source*: `HookContext`; *supposed* that the main session's is `null`). Subagents inherit the hooks of their parent (*documented*). The adapter counts a subagent from its `pre_agent` to its `post_agent` or its `session_end`; its events are never steps or sessions of their own, an approval or a question it waits for makes its parent need you, and the end of the parent's turn sets the count to zero.

### Permissions and questions

`pre_tool` "fires per tool call, before the user permission prompt" and can deny a call or rewrite its input (*documented*). No hook output approves a call, so Blossom cannot answer a permission of Vibe; it shows that the session needs you from the notification until the next event of work.

## Shape of the adapter

1. A process Blossom launches, listening on `~/Library/Application Support/Blossom/vibe/socket` with the rules of [../decisions/socket.md](../decisions/socket.md).
2. Seven entries `[[hooks]]` in `~/.vibe/hooks.toml`, one for each of `pre_agent`, `pre_tool`, `post_tool`, `pre_llm`, `notification`, `post_agent` and `session_end`, named `blossom-` and the type, with no `match`, `timeout` or `strict`.
3. Each command wraps the payload as `{"event":"<its type>","payload":<the payload>}`, runs `/usr/bin/curl -q`, sends all it writes to `/dev/null` and ends with `|| /usr/bin/true`, as Grok Build's do. The command of `pre_agent` also finds the terminal of the session with `terminalCapture` and `terminalHeaders` of the SDK. Each names `$HOME` and no other variable without a default.
4. The adapter keeps the session, its parent, the call, the title, the tool and the words of its step, whether it failed, the folder, the type of a notification and the terminal; the rest is dropped at once.
5. The adapter never sends `elicitation/create` or `session/request_permission`.

## Decisions

Provisional, listed under "Mistral Vibe adapter" in the provisional decisions of [README.md](README.md):

1. Hooks, observing; no answer from the notch, since no hook can approve.
2. Blossom's entries go into the user's `~/.vibe/hooks.toml`, after theirs, edited by lines and checked by reading the result again. Disconnect gives the bytes back.
3. The end of a turn comes from the notifications `turn_completed` and `turn_failed`; an interrupt is not seen.
4. `pre_llm` is installed, at the cost of a `curl` before each call to the model, so a session that waited for you shows working again once Vibe goes on.
5. `VIBE_HOME` is not followed. `vibe` is looked for in the `PATH` and the usual folders, `~/.local/bin` among them.
6. Identifier `vibe`, program `vibe`, commit scope `adapter`. The tile is named "Mistral Vibe", on `#fa520f` with the black mark `mistral` the catalog already ships, the logo of Mistral AI: Simple Icons 16.39.0 has no mark of Vibe alone.

## Not verified

The checks of [../../adapters/vibe/README.md](../../adapters/vibe/README.md#checks-by-hand) cover them, starting with the raw payloads of a logger.

1. The payload of every type, as the documentation and the source write it, and the full names of the tools.
2. The process of a hook, and that it ends with the session's `vibe`.
3. Which session a notification of an approval or a question names, also for a subagent.
4. The identifiers of a subagent.
5. That nothing follows `esc`.
6. That Vibe loads a `hooks.toml` that Disconnect emptied of everything, when Blossom created it.
