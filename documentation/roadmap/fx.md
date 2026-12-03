# fx

**Question.** fx is an open source coding agent of Vercel Labs, written in Zig and built to be embedded: a command line, `fx ask --json`, an ACP server with `fx acp`, and a JavaScript library, libfx. Can Blossom observe a session of fx that the user runs in a terminal, and if it cannot, what would starting sessions of fx from the notch through `fx acp` take?

**Answer.** fx can be observed, but only through hooks that are experimental, off by default and documented nowhere: its source has hooks in the format of Claude Code, read from `~/.fx/hooks.json` once the user turns on `experimental.hooks` and trusts each hook. No adapter is built: a mechanism its makers have not documented, that the user must first turn on, and that "any release can change or remove", is not a clean way yet. The other way, a client of `fx acp` for the sessions the user starts from the notch, is studied below and recommended as a piece of the SDK for any agent that speaks ACP, with fx as its first adapter, to be built once it can be tried by hand. Nothing was run: what follows rests on the source of fx at one commit and on its documentation.

## Sources

Read on 3 December 2026. No fx was installed or run, and nothing under `~/.fx` or elsewhere on the Mac of the maintainer was read.

| Source | What |
|---|---|
| [vercel-labs/fx](https://github.com/vercel-labs/fx), Apache 2.0 | Commit `3ed061a1` of 3 December 2026, after the release 0.0.18 of its changelog. Read, not copied |
| [fx.sh/docs](https://fx.sh/docs) | The pages of the command line, [ACP server](https://fx.sh/docs/using-fx/acp), [Permissions](https://fx.sh/docs/configure-fx/permissions) and [Stability](https://fx.sh/docs/stability) |
| [Running fx durably on Vercel](https://vercel.com/docs/agent-harnesses/fx) | libfx and its `hooks` for a program that embeds it |
| [acting.md](acting.md) and [../decisions/acting.md](../decisions/acting.md) | How Blossom acts on a session, what ACP offers, and the rule of a capability tried by hand |

A review read before this study said that the command line of fx has no hooks and no plugins, only skills. The source of today says otherwise; its documentation still says nothing of hooks.

## Can a session in the terminal be observed

| Way | What it gives | Whose sessions | Verdict |
|---|---|---|---|
| Hooks | Twenty-three events named as Claude Code names its own, `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `Stop`, `SubagentStart` and the rest, with `PreModelRequest`, `Interrupt` and `TurnEnd` of its own (*source*: `src/hooks/event.zig`). A command reads on its standard input `session_id`, `transcript_path`, `cwd`, `permission_mode`, `hook_event_name` and `fx_surface`, one of `interactive`, `ask`, `acp`, `libfx` and `subagent` (`src/hooks/protocol.zig`). A command is a text run by `/bin/sh -c`, or with `args` a program run without a shell; sixty seconds by default (`src/hooks/config.zig`, `src/hooks/limits.zig`). `PermissionRequest` can allow or deny | Every surface of fx, the terminal, `fx ask`, `fx acp` and libfx, once hooks are on | Possible, not built: see below |
| Where the hooks live | `~/.fx/hooks.json`, or under `FX_HOME`; a workspace and a project may add theirs; with `claude_settings: true` in that file, fx also runs the hooks of the settings files of Claude Code (`src/hooks/config.zig`, `Layer`) | | |
| What turns them on | `experimental.hooks` in `~/.fx/settings.json`, "Run hooks from hook files; fx runs only hooks you trust" (`src/core/config/settings_keys.zig`), off unless set (`src/core/config/config_runtime.zig`); each hook trusted by the user with `fx hook trust`, kept by its hash in `~/.fx/hooks-trust.json`, and refused when fx's own agent asks (`src/core/hooks_host/trust.zig`) | | |
| `fx ask --json` | The events of one run, on its standard output | Only the run that the reading program started | Not the user's sessions |
| `fx acp` | ACP over stdio | Only the sessions its client creates or loads | Not the user's sessions; the way to start one, below |
| libfx and its `hooks` | Callbacks for model calls, tools, approvals, subagents and saved sessions (*documented*: changelog 0.0.14) | Only the program that embeds libfx | Not the command line |
| Session files | | | Never read: a rule of Blossom |

The documentation of fx has no page on hooks, its changelog has no entry for them, and its stability page says "fx is experimental" and that "any release can change or remove commands, flags, settings, saved-data formats". So the hooks are *source* only.

### What an adapter of hooks would take, when it is time

The hooks follow the format of Claude Code, so the adapter would be a description of its tools and a template built by `hookTemplate` of the SDK, with a `HookDialect` where it differs, as [../architecture/adapters.md](../architecture/adapters.md) asks, writing `~/.fx/hooks.json`, a file of fx's own that the user rarely edits, as Grok Build's is. Its commands could run without a shell, with `args`. It would also need what the adapter of Kimi Code needed to be included in the app: `IncludedAdapter`, `location.rs`, the tests of connecting and of removal, the sentences and tests of the introduction and of the roster, `knip.json`, `turbo.json`, a logo from Simple Icons if it has one, the rows of `README.md` and of the landing, and the checks by hand. And two things no adapter needed yet:

1. **Turning hooks on.** Blossom would write `experimental.hooks: true` into `~/.fx/settings.json`, a file of the user's settings, which also turns on every hook the user had there, as connecting Codewhale turns `enabled` on; or ask the user to do it in `/settings`. The maintainer decides.
2. **Trusting them.** fx runs no hook the user did not trust, by its hash, so after Connect and after every Repair the user runs `fx hook trust` or trusts them in fx, as for Codex. Its own agent cannot trust them for the user.

`fx_surface` lets the adapter take `interactive` and leave the others; with `acp` taken, a session of fx inside T3 Code would show too, see below.

### A risk for the hooks of Claude Code

With `claude_settings: true`, fx runs the hooks of `~/.claude/settings.json`, Blossom's among them, and its payload carries `transcript_path`, the field the adapter of Claude Code takes as the mark of Claude Code. Its sessions would show as sessions of Claude Code, and its permission requests would be held by Blossom. Nothing guards against it today; it needs the user to turn that switch on. fx gives every hook `AI_AGENT=fx` in its environment (`src/core/hooks_host/process.zig`, line 54), and the guard of the installed hook could test it: `/bin/test "${AI_AGENT-}" = fx`, as it tests `GROK_HOOK_EVENT` and the others. One `/bin/test` costs about 1.5 ms, measured on a shared Mac under load; but the text of every installed hook of Claude Code changes, so every user of Claude Code would press Repair. A `claude` started by a command of fx's agent inherits the variable and would not show either. Not done here: the guard of Claude Code is the maintainer's to change.

## Starting sessions of fx from the notch through ACP

Blossom already starts and carries sessions, see [../decisions/acting.md](../decisions/acting.md): Claude Code's adapter runs one `claude -p` per session and answers its permissions on that same channel, which is the shape of a client of ACP. `fx acp` is that channel in ACP itself.

### What `fx acp` offers

*Documented*: started as `fx acp`, with `--permission-mode`, `--provider`, `--model` and `--effort` among its options; newline-delimited JSON-RPC 2.0 on its standard input and output, protocol version 1; `initialize`, `session/new`, `session/load`, `session/resume`, `session/prompt`, `session/cancel`, `session/close`, `session/set_mode`, `session/set_config_option` and `session/list`; one session and one prompt at a time on a connection; the updates "message chunks, thought chunks, `tool_call`, `tool_call_update`, `session_info_update`, `usage_update`, and `notice`". *Source*: it sends `session/request_permission` (`src/acp/server.zig`). "ACP uses your fx provider settings and credentials." A mode changed over ACP "is saved as your permission mode in `~/.fx/settings.json`" unless `--permission-mode` is given for the process.

### How far Blossom's protocol is from ACP

Blossom's protocol takes ACP's names where they meet, see [../architecture/protocol.md](../architecture/protocol.md), with Blossom as the client and the adapter as the agent. A bridge is a client of ACP on one side and an adapter of Blossom on the other:

| Blossom → bridge | Bridge → `fx acp` | Distance |
|---|---|---|
| `initialize`, answered with a manifest | Its own `initialize`, with `clientCapabilities` | Different: Blossom's carries agents, colors and capabilities; ACP's carries capabilities of the client and of the agent and ways to authenticate |
| `session/new` with `agentId`, `cwd` and `approval` | `session/new` with `cwd` and `mcpServers: []` | Close: the approval becomes `--permission-mode` on the command line, not a mode sent over ACP, so nothing is saved in the user's settings |
| `session/prompt`, one text | `session/prompt`, one text; `stopReason` back | The same, passed through |
| `session/cancel` | `session/cancel` | The same |
| `session/close` | `session/close`, then end the process | The same |
| `session/request_permission` to the host | `session/request_permission` from fx | The same shape, `toolCall` with `title`, `kind` and `content`, and options with their kinds: checked and passed through, the answer passed back |
| `session/update` with `status_update`, `activity_update`, `plan`, `context_update`, `subagents_update`, `output_update` | `agent_message_chunk`, `agent_thought_chunk`, `tool_call`, `tool_call_update`, `plan`, `session_info_update`, `usage_update`, `notice` | Translated: the status comes from the prompt, working while it runs and done or failed by its `stopReason` or its error; a tool call is a step and its title the activity; `plan` is the same; the chunks of text are not shown, as for every agent; `usage_update` and `notice` have no place |
| `elicitation/create` | Questions, unstable in ACP, not documented for fx | Left out |

So the distance is small on the requests and their answers, and real on the updates: ACP streams what the agent says and does, and Blossom wants a status, an activity and the steps. That translation is the same for every agent that speaks ACP.

### Specific to fx, or a bridge for every agent that speaks ACP

Gemini CLI, the Cursor CLI, OpenCode and Copilot CLI speak ACP themselves, and Claude Code and Codex through adapters of others, as [acting.md](acting.md) found.

| Option | Gains | Costs |
|---|---|---|
| An adapter of fx alone | The least code; the arguments, the modes and the quirks of fx in one place | The translation of ACP written for one agent and again for the next |
| One generic bridge, an adapter that runs any command the configuration names | One adapter for all | It cannot declare `start` for an agent nobody tried, against the rule; it would run a program a configuration names, which is the trust of the user's own command adapter, not of an included one; and each agent still differs in its modes, its permissions and how it ends |
| A piece of the SDK that is a client of ACP, `sdks/adapter`, and a thin adapter per agent, fx first | The translation written and tested once, against a double of an agent of ACP; each adapter names its program, its arguments, how each approval maps, and declares `start` only after it was tried by hand | One more piece of the SDK to keep in step with ACP |

Recommended: the third. The rule of [../../CLAUDE.md](../../CLAUDE.md), that an adapter of a real agent declares a capability only after it was tried by hand against that agent, is kept per adapter: the piece is tested with doubles, an adapter of fx ships observing nothing and declaring nothing until the maintainer tries `start` against a real fx, as was done for OpenCode and Claude Code.

### Account and permissions

A session started this way runs the user's own `fx`, found where Blossom finds tools, in the folder the user chose, with the provider and the credentials of the user's fx settings: it costs what the user's provider costs, and Blossom never reads, passes or stores a credential. Its modes: `ask` opens an approval for "unresolved sensitive calls"; `auto`, the default, sends reviewed actions to "a model check, not a user prompt"; `full-access` turns fx's checks off. Blossom's protocol has no value that asks nothing, so both of Blossom's approvals become `--permission-mode ask`: fx's documentation does not say which calls are sensitive, so "before commands" and "before every edit" cannot be told apart, and the panel would have to say so. The process is a child of the adapter, in its process group, and ends with it. The session is saved by fx like any other and can be resumed in the terminal; it would also reach an adapter of hooks with the surface `acp`, which such an adapter must leave out or it shows twice.

## fx inside T3 Code

T3 Code runs fx as `fx acp` (*source*: `packages/provider-fx/src/server/acpSupport.ts`, line 364, of T3 Code at commit `a75e74eb`). Today none of it shows in Blossom: no adapter reads fx, and the hooks of Claude Code are not involved unless the user turned on `claude_settings`. With an adapter of hooks and hooks on, its sessions would arrive with the surface `acp`, no terminal device and the bundle of T3 Code, so detail would say "In T3 Code"; their permissions are answered by T3 Code over ACP, so such an adapter should only observe them. See [t3.md](t3.md).

## Decisions for the maintainer

Decided on 3 December 2026: fx is set aside until its hooks are documented. Nothing below is built before that, starting its sessions through ACP included. When a page of hooks appears in the documentation of fx or in its changelog, this page is the place to start from.

1. Whether to build an adapter on the hooks of fx before fx documents them, or wait for a page of hooks in its documentation or an entry in its changelog. **Decided: wait.**
2. If it is built: whether connecting fx writes `experimental.hooks: true` into `~/.fx/settings.json`, or asks the user to turn it on.
3. Whether the guard of the hooks of Claude Code should also skip `AI_AGENT=fx`, at the cost of a Repair for every user of Claude Code. **Decided: yes, but not alone:** it goes in with the next change that already asks every user to repair, such as the one in [orca.md](orca.md).
4. Whether starting sessions through ACP is built as a piece of the SDK with an adapter per agent, as recommended, or as an adapter of fx alone. **Set aside** with the rest.
5. Whether the two approvals of the panel may both map to `ask` for fx, and how the panel says that they are the same.
