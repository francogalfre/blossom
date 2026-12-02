# Plan limits: what is built, and the study behind it

How much of a plan's usage limits is used, the five hour and weekly windows of Claude Code and Codex, now reaches Blossom. This page says what was built from the study below, the decisions the maintainer took, and keeps the study itself, so the reasons stay next to the code.

## What is built

- **The protocol carries limits.** An agent of a manifest may say it offers its limits and how: `"limits": "files"` when the adapter reads them from files on the Mac, `"limits": "command"` when it has to start the agent's own command line, which reaches its provider. The host then asks with the request `limits/read`, and the adapter answers the windows it read, `unavailable` or `failed`. The shape is in [../architecture/protocol.md](../architecture/protocol.md#limitsread), an addition within version `1`.
- **The core normalizes and decides.** Whatever the source, a window becomes one shape: a whole share from 0 to 100, rounded and capped, when it resets, in Unix seconds, and its length in minutes. A window whose reset has passed is dropped. The core decides when to ask, keeps the windows of each agent, raises the toast at a threshold and says whether a window is past it. Nothing above the core knows where a reading came from. The code is `crates/application/src/limits`.
- **Codex, from its logs.** On `limits/read` the adapter reads the end of the transcript the last hook of Codex named, at most its last MiB, and answers the last `token_count` of the bucket `codex`: its primary and secondary windows. No network, no process. It answers `unavailable` until a hook names a transcript, and when the transcript holds no limits, as for a key of the API. The app server of Codex is not built; it stays an option, see the decisions.
- **Claude Code, only when allowed, through an experimental request.** With "Start command lines to read limits" on, in Settings > General, and only then, the core asks the adapter of Claude Code, and the adapter starts the user's `claude` once and keeps it open while readings come, with `--print --verbose --input-format stream-json --output-format stream-json --no-session-persistence --tools "" --strict-mcp-config --settings '{"disableAllHooks":true}'`, and the environment of the adapter without `CLAUDE_CODE_ENTRYPOINT`, `CLAUDECODE`, `CLAUDE_CODE_SSE_PORT` and `CLAUDE_PROJECT_DIR`. It sends the control requests `initialize` and `get_usage` with `skip_behaviors: true`, and maps `rate_limits.five_hour` and `rate_limits.seven_day` to windows of 300 and 10 080 minutes. `rate_limits_available: false` is `unavailable`. The process is ended after 90 seconds without a reading, and when one does not answer in 25 seconds. `--verbose` is not in the study's list: the Agent SDK passes it, because print mode refuses output in `stream-json` without it (*supposed*: not run). **Nothing of this was ever run against a real `claude`**: it is built against the request as the study read it in the program, and tested against a script that answers what the study says it answers. Checks by hand are in [checks.md](checks.md#31-plan-limits).
- **Where they show.** In peek, under the header of the group of the agent, one short line, `5 h 62% · week 31%`, in the tertiary color and never in the color of the agent. A window past the threshold of the toast is a chip with the border of "needs you". The detail of a session of that agent shows the same windows with when each resets. See [../product/notch.md](../product/notch.md#peek).
- **A toast at a threshold.** "Warn when a plan limit passes", in Settings > General, Off by default, or 50, 75, 90 or 95 %. A window that reaches it raises one toast, "Codex used 82% of its 5 h limit", "It resets in 2 hr 10 min", once per window. It does not end hidden mode, like done, and plays the sound of "needs you" only while that sound is on.
- **The ring in idle is not built.**

### When the core asks

- Never more often than once a minute for an agent.
- While peek shows the group of the agent, or detail one of its sessions: once a minute.
- Otherwise only while the toast at a threshold is on: after a turn of that agent ends, at most every five minutes.
- Nothing for an agent with no session listed and none seen for an hour.
- A read that fails, or that the host does not see answered in thirty seconds, like the requests that act on a session, waits 5, then 15, then 30 minutes. The probe of Claude Code gives up after 25 seconds, so it answers `failed` before the host stops waiting. `unavailable` waits until a session of that agent reports again.
- An agent whose source is `command` is never asked while "Start command lines to read limits" is off. The test `a_command_line_is_never_asked_while_its_preference_is_off`, and `a_command_line_is_asked_for_limits_only_once_the_user_allows_it` through the notch and its adapter host, hold it; in the adapter, `nothing is started until the host asks for the limits` holds that the probe starts only on a request.

The core keeps the time of the next read and the adapter host rings it with one thread that sleeps until then; with nothing to read, nothing waits.

### Window identity

A toast is raised once per window. A window is the agent, its bucket, its length and its reset time, two resets within a minute being the same, since sources write them as seconds or ISO strings. The share is not part of it. A window whose reset passed is a new one. The windows already warned live in memory: after a restart, a window still past the threshold warns once more.

## Decisions

The maintainer followed the recommendation of the study. Each decision is provisional and listed in [README.md](README.md#plan-limits) with what was discarded.

1. **Limits enter the adapter protocol** within version `1`: the field `limits` of an agent and the request `limits/read`. The core normalizes them to one shape and nothing above it knows the source. Discarded: a plugin, which cannot raise a toast; vendor code in the core.
2. **Codex reads its logs**, in the adapter, with no network and no process. Discarded for now: the app server and `account/rateLimits/read`, kept as a future option for freshness after a reset and usage on another device.
3. **Claude Code is optional and off by default**, through `get_usage`, which its authors call experimental, with the options and the environment above, no session kept, no tools, no hooks, and the clear text that it starts the user's `claude` and talks to its provider. Discarded: installing or wrapping the user's `statusLine`.
4. **The polling of the study**, above. Discarded: polling in the background without the toast, and one process per read for Claude Code.
5. **Peek, by the group of the agent**, with the reset in detail, no color of the agent, and the color of state only past the threshold. Discarded: a panel of its own, a plugin.
6. **One toast per window**, off by default, 50 to 95 %, not ending hidden mode, with the sound of "needs you" only while it is on. Discarded: keeping warned windows across restarts, a sound of its own.
7. **No ring in idle.** Discarded: a ring on the ear or past the threshold.

## Study

What follows is the study as it was written, before the decisions. Its recommendation is what was built, with the differences said above.

### Goal

Say whether Blossom can learn how much of a plan's usage limits is used, the five hour and weekly windows of Claude Code and Codex, by asking each agent's own command line, as proposed:

- Codex: `codex -c features.plugins=false app-server`, JSON-RPC over stdio, `initialize`, `account/read`, `account/rateLimits/read`.
- Claude Code: `claude --print --input-format stream-json --output-format stream-json`, without session persistence, tools, MCP, setting sources or hooks, then the control requests `initialize` and `get_usage`, whose answer would carry `rate_limits.{five_hour,seven_day,...}.{utilization,resets_at}`.
- An environment without `CLAUDE_*` and `ANTHROPIC_*`, 25 seconds at most per read, every 60 seconds while shown and every 5 minutes in the background, retries after 5 to 30 minutes.

And, shorter: what a toast when a limit crosses a threshold, and a ring in idle with the share of the nearest limit, need from it. Nothing here is decided; the last sections list what the maintainer decides.

### How it was researched

Nothing was run against an account. Neither `claude` nor `codex` was started with a session, a prompt or `app-server`. Every statement comes from reading:

- the source of Codex at the tag `rust-v0.172.0` (commit `3d86e43b`), cloned shallow from [github.com/openai/codex](https://github.com/openai/codex), the tag [codex.md](codex.md) also read. `rust-v0.173.0` was published on 2 December 2026; its diff touches `account.rs` and `account_processor.rs` only for gateway sign-in, not for the rate limits read here. Paths are from `codex-rs/`;
- the Codex documentation, [learn.chatgpt.com/docs/app-server](https://learn.chatgpt.com/docs/app-server), which `developers.openai.com/codex/app-server` redirects to, read on 2 December 2026;
- the Claude Agent SDK repositories: [claude-agent-sdk-python](https://github.com/anthropics/claude-agent-sdk-python) at commit `c34ea6b0` (release `v0.2.189`) and [claude-agent-sdk-typescript](https://github.com/anthropics/claude-agent-sdk-typescript) at commit `897340f7` (release `v0.3.334`), whose repository holds the changelog and no source;
- the Claude Code documentation at [code.claude.com/docs](https://code.claude.com/docs/en/overview): hooks, status line, environment variables, the TypeScript SDK reference;
- the installed Claude Code 2.1.334, a single executable under `~/.local/share/claude/versions/`, searched with `grep -a` and `dd` and never executed, and `claude --help` of the same version. The installed Codex does not start (`spawn ... codex ENOENT` from its launcher), so `codex --help` was not read;
- the branch `plugin/spend` of this repository, read only, for the plugin `rollouts` (commit `48b5ce2e`), which shows the Codex limits from its logs.

A statement marked *documented* links the page. One marked *source* names a file of an open repository at the commit above. One marked *binary* was found as a string in Claude Code 2.1.334 (or its `--help`). One marked *supposed* is an inference and is not confirmed.

### Findings

#### Codex: `account/rateLimits/read`

- **It exists and is public.** The documentation has a section "Rate limits (ChatGPT)" with the request and an example answer (*documented*: [app-server](https://learn.chatgpt.com/docs/app-server)). Methods and fields that need `capabilities.experimentalApi` are refused without it; `account/rateLimits/read` is not marked experimental (*source*: [`app-server-protocol/src/protocol/common.rs`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server-protocol/src/protocol/common.rs), `GetAccountRateLimits`, with no `#[experimental]`). So a client can stay on the stable surface. [codex.md](codex.md) records that the documentation calls the remote app server "not supported for production workloads"; that is about `--remote`, not a local stdio server.
- **What it returns** (*source*: [`app-server-protocol/src/protocol/v2/account.rs`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server-protocol/src/protocol/v2/account.rs)): `rateLimits`, one snapshot, the bucket `codex` when there is one; `rateLimitsByLimitId`, every bucket by `limitId`; `ordinaryUsageAllowed`; `rateLimitResetCredits`; `accountId`; `rateLimitUpsell`. A snapshot has `limitId`, `limitName`, `primary` and `secondary` windows, `credits`, `planType`, `rateLimitReachedType` and spend-control fields. A window is `usedPercent` (an integer, rounded), `windowDurationMins` and `resetsAt` in Unix seconds. The window of the core type "can exceed 100" (*source*: `protocol/src/protocol.rs`, `RateLimitWindow`).
- **Parameters.** `excludeResetCreditDetails: true` skips "the separate reset-credit detail lookup for background usage polls"; `supportsLunaReserve` should stay off for "passive account usage readers" (*source*: `account.rs`, `GetAccountRateLimitsParams`; `backend-client/src/client/rate_limit_resets.rs`).
- **It calls no model; it calls the network.** The server sends `GET {base}/wham/usage`, or `/api/codex/usage` for the Codex API path style, with the user's credentials, plus the reset credit lookup unless excluded (*source*: `app-server/src/request_processors/account_processor.rs`, `get_account_rate_limits_response`; `rate_limit_resets.rs`, `rate_limit_status_url`). Without a ChatGPT sign-in it answers an error, "chatgpt authentication required to read rate limits" (*source*: the same function). So an API key user has nothing to show.
- **`account/read` is not needed.** The limits read already fails without ChatGPT auth. `account/read` takes the same global `account-auth` lock as sign-in (*source*: `common.rs`), and its answer holds the user identifier.
- **Codex itself polls every 60 seconds.** Its terminal interface refreshes the limits every 60 s, every 30 s at or above 75 %, 15 s at or above 90 % and 5 s at or above 99 % (*source*: [`tui/src/chatwidget/rate_limits.rs`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/tui/src/chatwidget/rate_limits.rs), `rate_limit_refresh_interval`).

#### Codex: what starting `app-server` costs

- **Hooks.** Codex builds the hooks of a session when the session is built (*source*: `core/src/session/mod.rs`, `build_hooks_config`), and `SessionStart` fires when a thread starts (*documented* in [codex.md](codex.md)). A connection that only initializes and reads limits starts no thread, so no hook runs (*supposed*: not run). Blossom's Codex hooks have no guard of their own, as `CLAUDE_CODE_ENTRYPOINT` is for Claude; `-c features.hooks=false` would make it certain (the feature `hooks` is stable, per [codex.md](codex.md)).
- **Plugins.** With the feature `plugins` on, its default (*source*: `features/src/lib.rs`), the server starts a sync of the curated plugin repository and a marketplace auto-upgrade at startup (*source*: `core-plugins/src/manager.rs`, `maybe_start_plugin_startup_tasks_for_config`). `features.plugins=false` avoids that network and those writes, as the proposal says.
- **Writes and telemetry left.** At start the server opens its SQLite state and log databases under `CODEX_HOME`, records a process start in OpenTelemetry when configured, and builds an analytics client (*source*: `app-server/src/lib.rs`, around `install_sqlite_telemetry`, `init_sqlite_state_db_with_fresh_start_on_corruption` and `log_db::start`). For a saved ChatGPT login it discovers workspace routing at startup, a network call (*source*: `app-server/README.md`, "Selected workspace routing"). No rollout file is written without a thread (*supposed*).
- **Time.** Not measured: the installed Codex does not start.

#### Claude Code: `get_usage`

- **It exists, and is experimental and undocumented.** The request schema in the program says "Requests the structured /usage data: session cost/usage totals plus claude.ai plan rate-limit utilization when available. Experimental — the response shape may change." (*binary*). The TypeScript SDK wraps it as `usage_EXPERIMENTAL_MAY_CHANGE_DO_NOT_RELY_ON_THIS_API_YET()`, added in 0.3.169, and its changelog keeps changing the answer: `model_scoped` in 0.3.191, totals in 0.3.277, `recommendations` in 0.3.305 (*source*: [`CHANGELOG.md`](https://github.com/anthropics/claude-agent-sdk-typescript/blob/897340f74c6ddab978d9a92ba79ba92e86c888b0/CHANGELOG.md)). The documented `Query` methods do not list it (*documented*: [TypeScript SDK](https://code.claude.com/docs/en/agent-sdk/typescript)). The Python SDK does not send it: its control requests are `initialize`, `interrupt`, `set_permission_mode`, `set_model`, `get_context_usage`, `mcp_status` and a few others (*source*: [`_internal/query.py`](https://github.com/anthropics/claude-agent-sdk-python/blob/c34ea6b06cd1bf820371297b8e82836fca0faa60/src/claude_agent_sdk/_internal/query.py)). No documentation page mentions `get_usage` (a search of `code.claude.com` found none).
- **What it returns** (*binary*): `session` (cost, durations, lines, model usage), `subscription_type`, `rate_limits_available`, false "when plan rate limits do not apply (API key, Bedrock, Vertex, or missing profile scope)", and `rate_limits` with `five_hour`, `seven_day`, `seven_day_oauth_apps`, `seven_day_opus`, `seven_day_sonnet`, each `{utilization, resets_at}` or null, and `model_scoped`, a list of `{display_name, utilization, resets_at}`. `utilization` is "Percentage of the window used, 0-100" and `resets_at` an "ISO 8601 timestamp". So the proposal's shape is right, with `resets_at` a string, not seconds.
- **It calls no model; it calls the network, and may answer from a cache.** The same program reads plan usage from `GET /api/oauth/usage` (*binary*), and the request option `skip_behaviors` exists "For callers that need only the plan rate limits, such as a usage meter" (*binary*). That `get_usage` uses that endpoint was not traced through the code (*supposed*). `model_scoped` is absent for "an answer served from cached data" (*binary*). Claude Code keeps the last reading as `cachedUsageUtilization`, with `fetchedAtMs` and `accountUuid`, in its global configuration, and does not write it again within 60 000 ms (*binary*; which file it lands in is *supposed*).
- **`skip_behaviors` is needed.** Without it the answer scans "every transcript touched in the last seven days" (*binary*): the user's conversations, read every poll.
- **Two scales.** The `rate_limit_event` of the stream gives `utilization` as a fraction, "0.0 - 1.0" (*source*: [`types.py`](https://github.com/anthropics/claude-agent-sdk-python/blob/c34ea6b06cd1bf820371297b8e82836fca0faa60/src/claude_agent_sdk/types.py), `RateLimitInfo`), `get_usage` as 0 to 100, and the status line as `used_percentage` 0 to 100.

#### Claude Code: what starting it costs

- **Blossom's own hooks are already covered.** Each command of [`adapters/claude/settings.json`](../../adapters/claude/settings.json) ends at once when `CLAUDE_CODE_ENTRYPOINT` is `sdk-cli`, which Claude Code sets for a headless run ([`adapters/claude/README.md`](../../adapters/claude/README.md), "Headless runs do not report", tested there). The probe also sends no prompt, so `UserPromptSubmit`, which starts a session in the adapter, never fires; Blossom installs no `SessionStart`. So no ghost session comes from Blossom's hooks. One exception: Claude Code keeps an entrypoint it is started with (same README), so the probe must not inherit `CLAUDE_CODE_ENTRYPOINT`.
- **Other hooks are not covered.** `SessionStart` runs under `-p`: a `SessionStart` hook can supply `initialUserMessage` in "non-interactive mode with the `-p` flag" (*documented*: [hooks](https://code.claude.com/docs/en/hooks)). So every probe would run the user's own `SessionStart` and `SessionEnd` hooks and those of other tools. `--settings '{"disableAllHooks": true}'` turns hooks off "for one run whatever the project's settings say", and "Only `disableAllHooks` set at the managed settings level can disable managed hooks" (*documented*: the same page). Managed hooks still run.
- **Which mode.** `--bare` skips hooks, plugin sync and prefetches, but "OAuth and keychain are never read" (*binary*: `--help`), so a subscriber's limits cannot be read with it. `--safe-mode` turns hooks, plugins, MCP servers and more off while "Auth, model selection, built-in tools and plugins, and permissions work normally" (*binary*: `--help`); that it answers `get_usage` is *supposed*. `--setting-sources` limited to nothing would also drop the user's `env` and `apiKeyHelper`, and could read another account than the user's sessions (*supposed*). `--no-session-persistence` keeps sessions off the disk, only with `--print`; `--tools ""` gives no built-in tools; `--strict-mcp-config` skips MCP servers not given (*binary*: `--help`).
- **Network and writes at start.** That `--bare` skips "plugin sync, attribution, auto-memory, background prefetches, keychain reads" (*binary*: `--help`) suggests a normal start does them, each time (*supposed*). An `sdk-cli` entrypoint is counted as the client `claude_code_sdk` (*binary*). `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` disables nonessential traffic (*documented*: [environment variables](https://code.claude.com/docs/en/env-vars)).
- **The environment.** Removing every `CLAUDE_*` and `ANTHROPIC_*` variable also removes the user's `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` and `CLAUDE_CONFIG_DIR` (*binary*: the name is read by the program), turning traffic back on and pointing at another configuration. An adapter started from Finder already lacks what only a shell exports ([../decisions/commands.md](../decisions/commands.md)), so the account a probe reads may not be the one of the terminal (*supposed*). Removing only `CLAUDE_CODE_ENTRYPOINT` and the variables of a running session is enough for the hooks.
- **Time and memory.** Not measured. The program is a 401 MB executable; starting it every minute is likely to cost more than the read (*supposed*). With `--input-format stream-json` the process can stay open and answer several control requests, so one long-lived process would pay the start once (*supposed*).

#### What local logs already say

- **Codex writes its limits.** A `token_count` event is `{info, rate_limits}`, `rate_limits` a `RateLimitSnapshot` (*source*: [`protocol/src/protocol.rs`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/protocol/src/protocol.rs), `TokenCountEvent`), and `TokenCount` is always persisted in the rollout file (*source*: [`rollout/src/policy.rs`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/rollout/src/policy.rs), `persisted_event_msg`). The values come from the headers of each model response, `x-codex-primary-used-percent`, `-window-minutes`, `-reset-at` and the secondary ones, and from a usage-limit error (*source*: `codex-api/src/rate_limits.rs`; `core/src/session/turn.rs`). In the logs a window is `used_percent` (a float), `window_minutes` and `resets_at`. The plugin `rollouts` on `plugin/spend` already shows them. A reading is as old as the last response; usage on another device or in the cloud is not in it; [codex.md](codex.md) records that transcripts are "not a stable interface".
- **Claude Code gives limits to its status line, not to a file.** The JSON a status line command receives has `rate_limits.five_hour` and `rate_limits.seven_day`, each `used_percentage` 0 to 100 and `resets_at` in Unix seconds, "only for claude.ai Pro, Max, and Ultra subscribers", "only after the first API response in the session", and a window is dropped "once its `resets_at` time passes" (*documented*: [status line](https://code.claude.com/docs/en/statusline)). It runs again when an assistant message arrives or on its `refreshInterval`. There is one `statusLine` per settings file, usually the user's own. No documentation says the transcripts hold limits; the cache `cachedUsageUtilization` above is internal and sits next to account data (*binary*).

#### Where it fits Blossom

- **Not a plugin.** A plugin "cannot start processes" ([../architecture/plugins.md](../architecture/plugins.md), "Permissions"), and "has no timer and cannot start a call or wake the host" ([../plugins.md](../plugins.md)). It answers with blocks to draw, which the core cannot read as a limit. So a plugin, `rollouts` included, can show limits in its panel but cannot raise the toast at a threshold or feed the ring in idle.
- **Not the core.** The core already runs processes: the login shell once per launch and `gh repo list` when asked ([../decisions/connecting.md](../decisions/connecting.md), "Finding the agents"). Arguments of Claude Code and Codex in the core would tie it to two vendors, against "Bring your own agent. Nothing is hardcoded to a vendor" ([../product/vision.md](../product/vision.md)).
- **The adapter.** An adapter is a process and may start one ([../architecture/adapters.md](../architecture/adapters.md)); [../decisions/commands.md](../decisions/commands.md) says "Nothing starts `claude` today" and keeps `~/.local/bin` for the first adapter that does. The protocol has no message for a limit ([../architecture/protocol.md](../architecture/protocol.md), "Messages"); an addition keeps version `1`, as `session/closed` and the other additions did.

### Options

| Option | What it takes | Costs |
|---|---|---|
| A. The adapter asks the command line | A notification from adapter to host, such as `agent/limits` with the agent, each window's bucket, length, share and reset, the time read and the source; core state per agent; the probe in `adapters/claude` and `adapters/codex` | Network with the user's credentials; a process started or kept per agent; for Claude an experimental request that may change in any release; [../privacy.md](../privacy.md) and commands.md become untrue ("nothing found is run") |
| B. The adapter reads what is local | The same notification. Codex: on `Stop`, the adapter reads the last `token_count` of the `transcript_path` the hook payload carries. Claude: a status line command that posts `rate_limits` to the socket | No network, no process. Codex readings as old as the last response, from an unstable file. Claude needs Blossom to own or wrap the user's `statusLine` |
| C. The core asks the command line | Vendor code in the core | Breaks "bring your own agent" |
| D. Plugin only | Nothing new | `rollouts` as it is: a panel, no toast, no ring |

### Recommendation

1. **Carry limits in the protocol, from the adapter.** One addition within version `1`; the core normalizes every source to one shape: share 0 to 100, reset in Unix seconds, window length in minutes. The toast at a threshold and the ring in idle read that state and never know the source.
2. **Codex: logs first (B), the app server as an opt-in.** The adapter already hears `Stop` and gets `transcript_path`; reading back to the last `token_count` costs nothing on the network. Offer `account/rateLimits/read` behind a setting for freshness after resets and usage elsewhere, with `-c features.plugins=false -c features.hooks=false`, `excludeResetCreditDetails: true`, no `account/read`, no `experimentalApi`.
3. **Claude: opt-in only, off by default.** `get_usage` is the only way to read Claude's plan limits without a session, and it says it may change. If turned on: one long-lived `claude --print --input-format stream-json --output-format stream-json --no-session-persistence --tools "" --strict-mcp-config --settings '{"disableAllHooks":true}'`, `skip_behaviors: true`, started while something shows limits and closed after; the environment of the adapter minus `CLAUDE_CODE_ENTRYPOINT` and session variables only; a read that answers `rate_limits_available: false` stops polling until the next session. The status line route (B) is the alternative without network, if the maintainer accepts wrapping the user's status line.
4. **Polling.** Never below 60 s: Codex's own interface polls at 60 s, and Claude Code keeps its reading for 60 s. While a panel or a ring shows limits: every 60 s. In the background, only when the toast at a threshold is on: after a turn of that agent ends, at most every 5 minutes, and once when the nearest window resets. No poll while no session of the agent was seen for an hour. 25 s per read; on failure 5, then 15, then 30 minutes; on an auth error, nothing until a session of that agent reports again.

### A toast at a threshold

- **Needs** limits in core state (the protocol addition above), from the Codex logs read in the adapter, from the command line, or both. A plugin cannot raise it.
- **Once per window.** The identity of a window is the agent, the bucket (`codex`, `five_hour`, ...), its length and its reset time, compared within a minute, since the sources write it as seconds, an ISO string or rounded values (*supposed*: that a reset time is stable between two reads was not checked). The share is not part of it. So a reading from logs and then from the probe of the same window is one window, and does not toast twice. A window whose reset passed is a new one.
- **Fit.** One threshold in preferences, 50 to 95 %, off by default. A new toast kind beside done, failed and needs you ([../product/notch.md](../product/notch.md), "Toasts in order"); like done, it does not end hidden mode. Whether it plays a cue, and whether toasted identities survive a restart (a weekly window outlives most launches), are open.

### A ring in idle

- **Needs** the same state as the toast, fresh while shown. For Codex the logs are fresh exactly while a session works, which is when the ear is drawn.
- **The principle.** "Invisible until needed. With nothing running, the notch looks exactly like the hardware" ([../product/vision.md](../product/vision.md)), and the first launch says "The rest of the time this is just your notch" ([../design/panels.md](../design/panels.md), "Welcome"). A ring with nothing running breaks both. Ways to keep them: draw it only on the ear, which exists only while agents run; or only past the threshold of the toast, as a state that needs attention; off by default; and no agent color for it, since identity color is never state.

### Decisions for the maintainer

Answered: see Decisions above.

### Not verified

1. That `account/rateLimits/read` answers on a stdio app server with only `initialize`, and how long the server takes to start.
2. That an app server with no thread runs no hook and writes no rollout file.
3. That `get_usage` answers before any user message, with `--safe-mode` or `disableAllHooks`, and with `rate_limits` filled for a subscriber.
4. That `get_usage` reads `/api/oauth/usage` and calls no model, and how often it answers from its cache.
5. That `--settings '{"disableAllHooks":true}'` also turns off the hooks of installed plugins.
6. How long `claude --print` takes to start and how much memory it holds while kept open.
7. That a window's reset time is the same from one read to the next, for both agents.
8. That the account a probe reads, from an adapter started from Finder, is the account of the user's terminal sessions.
9. That `claude --print` needs `--verbose` for output in `stream-json`, and that the probe as built starts and answers at all.
10. That the `token_count` of a Codex transcript is written before the `Stop` hook of its turn, so a read right after the turn sees it.
