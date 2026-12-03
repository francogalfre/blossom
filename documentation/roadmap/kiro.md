# Kiro CLI adapter

## Goal

Kiro CLI, the program `kiro-cli` of AWS, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps and how many subagents run, and its permission prompts answered from the notch with Allow and Reject.

**State: built, from the documentation only.** The adapter is in `adapters/kiro`, connected with one click like the others, and was never run against a real Kiro CLI: nothing below is *tested*. What a run must show is in "Not verified" and in the checks of [../../adapters/kiro/README.md](../../adapters/kiro/README.md#checks-by-hand).

## How it was researched

Kiro CLI was not installed or run, and nothing under `~/.kiro` was read. Every statement comes from the pages of kiro.dev as they read on 2 December 2026, fetched whole and read with the code blocks of each tab, marked *documented* with the page:

- [Hooks](https://kiro.dev/docs/hooks/), updated 15 November 2026: the file, its fields and where it lives.
- [Hook types](https://kiro.dev/docs/hooks/types/), updated 30 November 2026: the triggers, where each runs, the payloads and the answers.
- [Hook actions](https://kiro.dev/docs/hooks/actions/), [Troubleshooting](https://kiro.dev/docs/hooks/troubleshooting/) and [CLI V3 hooks migration](https://kiro.dev/docs/cli/v3/hooks-migration/).
- [Tools](https://kiro.dev/docs/tools/): the identifiers of the built-in tools of V3.
- [Installation](https://kiro.dev/docs/getting-started/installation/) and [Local command sandbox](https://kiro.dev/docs/sandbox/).

The program's source is not public. A statement marked *supposed* is an inference from the pages and is not confirmed.

## Kiro hooks

### The file

- A hooks file is `{"version": "v1", "hooks": [...]}`. Each hook has `name`, `trigger`, an optional `matcher`, `action` with `type` `command` and its `command`, or `agent` and its `prompt`, an optional `timeout` in seconds, 60 by default and `0` for none, and `enabled`, true by default (*documented*: Hooks).
- Project hooks live in `.kiro/hooks/*.json`. **Kiro CLI V3 also loads every file of `~/.kiro/hooks/`**, beside the project's; any `.json` name works and a file may hold several hooks (*documented*: Hooks). So Blossom writes a file of its own, `~/.kiro/hooks/blossom.json`, as it does for Copilot CLI, and no file of the user is merged.
- `hooks` is a list, not an object keyed by event as for the other agents, and a hook names its command in `action.command`. Connecting has a shape of its own for it, `Listed`, see [../decisions/connecting.md](../decisions/connecting.md).
- Kiro CLI moves its settings with `KIRO_HOME` (*documented*: Local command sandbox, for `settings/sandbox.json`). That the hooks folder moves with it is *supposed*; Blossom writes the default folder.

### How a command hook runs

- "Command actions run a shell command in your project root. The command receives session context as JSON on STDIN" (*documented*: Hooks). Which shell, and so what `$PPID` is, is not documented.
- Exit 0: what the hook prints is added to the context of the agent for `SessionStart` and `UserPromptSubmit`, and read as a decision where the trigger takes one. Exit 2 blocks `PreToolUse` and, from 3.7, `UserPromptSubmit`; other statuses show a warning and go on (*documented*: Hook actions, Hook types). So every hook of Blossom prints nothing and exits 0, except the permission hook, which prints the answer.
- The local command sandbox wraps "terminal commands the agent runs" and stdio MCP servers; hooks are not in its list (*documented*: Local command sandbox). That a hook reaches the socket with the sandbox on is *supposed*.

### The triggers

| Trigger | Kiro CLI | Payload (*documented* unless said) | Used |
|---|---|---|---|
| `SessionStart` | V3 | `hook_event_name`, `cwd`, `session_id` (shown for its alias `agentSpawn`) | No: a session shows with its first prompt |
| `UserPromptSubmit` | yes | the same and `prompt` on standard input; the IDE gives the prompt in `USER_PROMPT` instead | Starts the session, names it |
| `PreToolUse` | yes | the same and `tool_name`, `tool_input` | A step starts |
| `PermissionRequest` | V3 3.4.0+ | the same and `permission` with `capability`, `resource`, `command`, `paths` as they apply | Held for Blossom |
| `PostToolUse` | yes | the same and `tool_response`, `{"success": true, "result": [...]}` in its example | A step ends |
| `Stop` | yes | `hook_event_name`, `cwd`, `session_id` | The turn ends |
| `SubagentStop` | V3 | the same and `agent_id`, `agent_name`, `last_assistant_message` | No: there is no start |
| `SessionEnd` | V3 | not shown; the common fields are *supposed* | The session closes |
| `PreCompact`, `PostCompact` | V3 3.1.0+ | `PostCompact` adds `summary` and `summary_path` | No |

- No payload carries a transcript path or an identifier of a tool call, and there is no notification trigger and no question trigger (*documented*, by omission).
- Tool identifiers of V3 are `read_file`, `list_directory`, `file_search`, `grep_search`, `fs_write`, `fs_append`, `str_replace`, `delete_file`, `execute_bash`, `remote_web_search`, `web_fetch`, `invoke_sub_agent`, `introspect`, `code`, `knowledge` (*documented*: Tools). `fs_read` and `grep` are names of CLI 2.x, "not a Hook or runtime ID". A tool of an MCP server is `mcp_<server>_<tool>`, lowercased and sanitized (*documented*: Hook types). Of the inputs, only `read_file` with `path` is shown; the fields of the others are *supposed*.

### Permissions

- `PermissionRequest` "runs after Kiro evaluates its permission policy and immediately before a tool call would prompt you". It does not run when the policy already allows or denies the call, or when a `PreToolUse` hook allowed it. Only command actions run on it (*documented*: Hook types).
- The answer is `{"hookSpecificOutput": {"decision": {"behavior": "allow"}}}`, or `"deny"` with `message`, which goes back to the agent. Exit 2 denies. "0 without a valid decision, or Other: Kiro shows the prompt as usual." Any other field, `permissionDecision` included, keeps the prompt. A deny from any hook wins (*documented*).
- Each answer is for that call only, and Kiro does not keep it as a rule. The hook cannot override a policy deny, change the input, or answer a protected-path, organization or administration prompt (*documented*). So Blossom offers Allow and Reject, and no Always.
- What the terminal shows while the hook runs is not documented. That it shows nothing until the hook ends is *supposed*, from "immediately before a tool call would prompt you".

### Finding it

The Homebrew cask `kiro-cli` "links it into Homebrew's binary directory", `/opt/homebrew/bin` on Apple silicon (*documented*: Installation). The install script, `curl -fsSL https://cli.kiro.dev/install | bash`, puts it in `~/.local/bin` on Linux (*documented*); that it does the same on macOS is *supposed*. Both folders are among those Blossom looks in, with the `PATH` of the login shell, so the program `kiro-cli` needs no folder of its own.

## Shape of the adapter

- Six hooks: `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `Stop`, `SessionEnd`. Each posts its payload as it came to the socket with `/usr/bin/curl -q`, in one second at most, and prints nothing; the permission hook waits sixty seconds at most, prints the answer, and has a `timeout` of 65 so that `curl` gives up before Kiro does.
- A session starts with a prompt or a permission request, works on a prompt, a tool or a request, completes on `Stop` and closes on `SessionEnd`, or when its process is gone. Steps pair a `PostToolUse` with the oldest running call of the same tool, since there is no identifier.
- The permission rules are those of the Claude Code adapter: a request leaves the panel when the call it is for runs, when the turn ends or a new prompt comes, when the session ends, or when the hook gives up. A request that ends without an answer and was not withdrawn by Kiro leaves the session needing you, because Kiro then shows its prompt.
- Subagents are the `invoke_sub_agent` calls under way, since only their stop has a trigger.
- The hook of `UserPromptSubmit` also runs `terminalCapture` of the SDK and sends what it finds with `terminalHeaders`; see [../decisions/place.md](../decisions/place.md). Which shell and environment a hook gets is not documented, and the local command sandbox does not list hooks (*documented*), so that the variables of the terminal and `/bin/ps` reach it is *supposed*; without them it sends less or nothing and prints nothing.
- A permission request carries its title alone. `tool_input` of `PermissionRequest` is "the effective input, after any Pre Tool Use rewrite", and the `permission` object "carries whichever of `capability`, `resource`, `command`, and `paths` apply to the call" (*documented*: Hook types), but neither the fields of a tool's input nor what each of those holds is documented beyond `read_file` with `path`. Sending a command or a change read from a guessed field could show the user something other than what runs, so the adapter sends no `kind` and no `content`.
- No logo: Simple Icons does not carry the mark of Kiro at the pinned version, see [../design/logos.md](../design/logos.md), so the tile shows initials.

## Not verified

Each needs `kiro-cli` 3.4.0 or later, signed in. The checks of [../../adapters/kiro/README.md](../../adapters/kiro/README.md#checks-by-hand) cover them.

1. Which shell runs a command hook, and whether `$PPID` is the `kiro-cli` process for the whole session.
2. That `hook_event_name` is the PascalCase trigger; the adapter also reads a camelCase one.
3. What `SessionEnd` carries.
4. The input of every tool but `read_file`, and that `PostToolUse` carries `tool_response.success`.
5. What the terminal shows while the permission hook waits, and that the prompt follows a hook that ends without a decision.
6. Whether the tools of a subagent fire the hooks of the session, and with which `session_id`.
7. What follows an interrupted turn.
8. That the global hooks folder loads in every folder, and that `{"version": "v1", "hooks": []}` loads without an error.
9. That hooks run outside the local command sandbox.
10. Where the install script puts `kiro-cli` on macOS.
11. That the hook of a prompt finds the terminal of the session, and what `permission.command` and the input of `execute_bash`, `fs_write` and `str_replace` hold, which would let a request carry what it would do.
