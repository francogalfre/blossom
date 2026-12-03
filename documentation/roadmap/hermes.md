# Phase 38: Hermes Agent adapter

## Goal

Hermes Agent, the agent of Nous Research and its program `hermes`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its first message as its name, its tool calls as steps, its subagents, and when it waits for an approval, an answer or a password.

**State: built, from the documentation and the source, observing.** The adapter is in `adapters/hermes`, connected with one click like the others, and was never run against a real Hermes: nothing below is *tested*. Its approvals, questions and passwords are answered in Hermes. What a run must show is in "Not verified" and in the checks of [../../adapters/hermes/README.md](../../adapters/hermes/README.md#checks-by-hand).

## How it was researched

Hermes was not installed or run, and nothing under `~/.hermes` was read. Its documentation and its source, open under MIT, were read at commit `1c4915270ca55f88af9e5777d30112b3e41afa7d` of [NousResearch/hermes-agent](https://github.com/NousResearch/hermes-agent), 2 December 2026: `website/docs/user-guide/features/hooks.md`, served as [Event Hooks](https://hermes-agent.nousresearch.com/docs/user-guide/features/hooks), `agent/shell_hooks.py`, `hermes_cli/_subprocess_compat.py`, `hermes_cli/plugins.py`, `hermes_cli/hooks.py`, `hermes_cli/main.py`, `approval/human_input_hooks.py`, `agent/subagents/spawn.py`, `tools/calls.py`, `tui_gateway/session_lifecycle.py` and the schemas of `tools/file_tools.py` and `tools/terminal_tool.py`. A statement marked *documented* is on that page; *in the source* is read in the code at that commit; *supposed* is an inference.

## Hermes hooks

### The file

- Shell hooks are `hooks:` of `~/.hermes/config.yaml`: events, each a list of entries with `command`, and optionally `matcher`, a regular expression for `pre_tool_call` and `post_tool_call` only, `timeout`, 60 by default and 300 at most, and `fail_closed`, false by default (*documented*). `hooks:` may also hold `outbound` and `output_spill`, which are not events (*in the source*). Beside it, `hooks_auto_accept` (*documented*); Blossom never touches it.
- Hermes writes the file itself, keeping comments and quotes with a round trip of `ruamel` (*in the source*: `roundtrip_yaml` in `hermes_yaml.py`). Blossom recognizes its entries by the socket their `command` names.
- A profile has its own `config.yaml` under `~/.hermes/profiles/<name>`, and `HERMES_HOME` moves the folder (*documented*, *in the source*). Blossom follows neither.

### How a command runs

- The command is split with `shlex.split` after `os.path.expanduser`, and run with `shell=False` in a process group of its own, the payload as JSON on standard input (*documented*; *in the source*: `split_command_line` is `shlex.split` outside Windows). So `||`, `{ }` and redirections mean nothing there: every hook of Blossom's is `/bin/sh -c '<script>'`, the script holding no single quote, which `shlex.split` gives back as exactly three arguments. A test runs the `shlex` of the Python of the system on each command of the template.
- `pre_tool_call` blocks with `{"decision": "block"}`, `{"action": "block"}` or exit 2, rewrites with `modify`, and escalates to the human gate with `{"action": "approve"}`, which never approves; `pre_llm_call` adds to the message what it prints as `context`; everything else fails open (*documented*). Every hook of Blossom's prints nothing and exits 0.
- **Consent.** Hermes asks once for each pair of an event and the exact text of its command, and keeps the answer in `~/.hermes/shell-hooks-allowlist.json`; changing the text asks again. Only a foreground `hermes chat` or `hermes rl` asks; the gateway, cron, ACP and CI never do and skip a hook nobody allowed, unless `--accept-hooks`, `HERMES_ACCEPT_HOOKS=1` or `hooks_auto_accept: true` (*documented*). So the nine hooks run one command that names no version, and the row of Hermes Agent says to allow them in `hermes chat`. Blossom never reads or writes the allowlist.
- **Where the turns run.** Every turn of `hermes` and `hermes chat` runs in the gateway of Hermes, which owns the hooks; on macOS it is a job of launchd (*in the source*: `_chat_runs_at_gateway` in `hermes_cli/main.py` and `gateway_launchd_runtime.py`). So `$PPID` of a hook is the gateway, no terminal holds it, and the `cwd` of a payload is the folder of the gateway process, `Path.cwd()`, not the folder the session works in, which the gateway keeps per session (*in the source*: `_payload_fields` and `tui_gateway/session_workdir.py`).

### The payload

Every payload carries `hook_event_name`, `tool_name` and `tool_input`, null outside the tool events, `session_id`, the session or the parent's, `""` when unknown, `cwd`, `profile` and `extra`, every other argument of the event (*documented*).

| Event | Its fields in `extra` | The adapter reports |
|---|---|---|
| `pre_llm_call` | `user_message`, `conversation_history` whole, `is_first_turn`, `model`, `platform` (*documented*) | The session started if unknown, working, a new turn; the title from the first message seen |
| `pre_tool_call` | `task_id`, `tool_call_id`, `turn_id` (*in the source*) | Working; a step |
| `post_tool_call` | `tool_call_id`, `result`, `status` `ok` or `error` (*in the source*) | The step completed or failed |
| `on_human_input_request` | `kind`: `sudo`, `clarify`, `approval`; `request_id`, `prompt` redacted (*documented*) | Needs you on those three kinds |
| `on_human_input_resolved` | the same, and `outcome` (*documented*) | Working again |
| `subagent_start` | `child_session_id`, `child_subagent_id`, `child_goal` (*documented*) | One subagent more; the child session is never shown |
| `subagent_stop` | `child_status`, `child_summary`, no child identifier (*documented*) | One subagent fewer |
| `on_session_end` | `completed`, `failed`, `interrupted`, at the end of every turn (*documented*) | Failed when `failed`, else done |
| `on_session_finalize` | `platform`, when a session is torn down (*documented*; *in the source*: `_finalize_session` of the gateway) | Closed |

`pre_approval_request` and `post_approval_response` name the session by `session_key` and give the hook no `session_id`, so they are not installed. Whether the shell hooks of `on_human_input_request` and `on_human_input_resolved` run for a `hermes chat` is *in the source*: `human_input_request` fires them through `invoke_hook`, the dispatcher shell hooks are registered with, around the prompts of approvals, `clarify`, `sudo` and elicitations; that the gateway knows the `session_id` there, from the context of the approval, is *supposed*.

The tools whose step names a file are `read_file`, `write_file` and `patch`, all with `path` (*in the source*); `terminal` carries no description of its command.

## Decisions

- The hooks are entries under `hooks:` of `~/.hermes/config.yaml`, after the user's, written by the edit of YAML of [../decisions/connecting.md](../decisions/connecting.md#files-in-toml-and-yaml), its first real use; Disconnect gives the file back as it was.
- Nine events, one entry each, all running `/bin/sh -c '<script>'` with the same script, which posts the payload as it came with `curl --json`, prints nothing and exits 0; no `matcher`, `timeout` or `fail_closed`.
- No approval, question or password is answered from the notch.
- A session has no folder, project or branch, and no terminal.
- A session starts with its `pre_llm_call`; `on_session_finalize` and the end of the gateway close it. `on_session_end` ends a turn.
- The packager of the SDK and the manifest of a package accept a template in `.yaml`, which they refused.
- The tile shows initials on `#f2f2f0` with black, and is named "Hermes Agent": the entry `hermes` of Simple Icons 16.39.0 is the mark of a parcel service, and Nous Research has none there.

## Not verified

1. That the hooks of `on_human_input_request` and `on_human_input_resolved` run from the gateway for a `hermes chat`, with its `session_id`.
2. That the gateway runs the hooks of every turn, so that `$PPID` is the gateway for every event.
3. That `on_session_finalize` comes when a `hermes chat` quits.
4. That a child of `delegate_task` runs its own `pre_llm_call` and `pre_tool_call` under the `child_session_id` of `subagent_start`.
5. That the first `hermes chat` asks nine times, once per event, and not again after an update of Blossom.
