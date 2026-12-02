# Codex usage

A Blossom plugin that adds up the tokens Codex used, from the logs Codex writes on the Mac, estimates what they would cost at the list prices of OpenAI, and shows the limits of the plan as Codex last read them. Its folder is `rollouts`, the name Codex gives its logs.

| Contribution | What it shows |
|---|---|
| Indicator | `Codex usage`, the total of today and, when Codex read its limits today, the most used of them, such as `185.6k today, 42% of 5 hours`; `+` after the total when it could read only part of the logs; or `Not granted`, `No logs` |
| Panel | The limits of the plan, when the logs read hold them: one meter per window, named by its length, with the share used and when it resets; the tokens and their cost at list prices, with the date of the prices; one row per model with its tokens and cost; for the last 7 days and this month, one meter per day; one meter per project, the 20 that used most; chips with the input, output, cache written and cache read tokens; buttons for the other periods |
| Commands | "Today", "Last 7 days" and "This month", each the panel of that period |

The panel reads again each time it opens, and the indicator each time peek asks for it. Today is the panel; each other period is read by its own command, in a call of its own.

**What it is not.** The cost is an estimate at the list prices of the OpenAI API, standard processing, as the page of prices read on the date the panel shows. It is not a bill: a ChatGPT plan is not charged by the token, and batch, flex, fast or regional processing and discounts are not seen in the logs. See [the decision](../../documentation/decisions/prices.md).

## What it asks for

Files only, and no network. It asks to read files under two paths, and one folder you may choose:

- `~/.codex/sessions`, where Codex writes the log of each session, `sessions/<year>/<month>/<day>/rollout-<time>-<thread>.jsonl`;
- `~/.codex/archived_sessions`, where Codex moves the logs of the sessions you archive;
- `sessions`, the sessions folder of Codex, which you choose in the Plugins pane of settings when `CODEX_HOME` keeps Codex elsewhere: choose `sessions` inside that folder, never the folder itself, which also keeps your login.

It never asks for `~/.codex` itself, where Codex keeps `auth.json`. The two paths are one switch in settings and the folder its own grant, separate from those of the plugin of Claude Code. Until one is granted, the indicator says `Not granted` and the panel says what to turn on. The archived sessions of a `CODEX_HOME` you chose are not read.

## What it reads

Every `.jsonl` log under those paths, three levels deep, written since the start of the period, newest first, each back from its end. A folder or a file whose name starts with a dot is never listed into or read. Each line of a log is one JSON object, `{"timestamp", "type", "payload"}`, and the plugin keeps only:

- lines of type `turn_context`: the model, and the last folder of `cwd` as the name of the project;
- lines of type `token_usage_record`: the identifier of the thread, the identifier of the response, the model and `usage`, the tokens of one response;
- lines of type `event_msg` whose payload is a `token_count`: `info.last_token_usage` and `info.total_token_usage`, and `rate_limits`.

Of `usage` it keeps `input_tokens`, `cached_input_tokens`, `cache_write_input_tokens` and `output_tokens`. The input it shows is the input less what was read from the cache and written to it, since Codex counts both inside its input; the reasoning tokens are part of the output and are not added again. It never keeps or shows what was said: no prompt, no answer, no command, no path but the last folder of a project, which is shown in printable ASCII only, like the name of a model.

**Each response once.** A response is counted by its `token_usage_record`, once by its identifier, whatever log it is read from. A record that names another thread than the one in the name of its log is a copy of the history of the thread it was forked from, and is not counted. A log without any record, written by a version of Codex before them, is counted by its `token_count` events instead: each adds its `last_token_usage`, once for each pair of `last_token_usage` and `total_token_usage`, so an event that only repeats the totals while the limits change adds nothing. The logs of subagents and reviews are logs of their own threads, and count their own responses.

**The limits.** Each `token_count` may carry `rate_limits`, the limits the server of OpenAI gave with that response: up to two windows, each with `used_percent`, `window_minutes` and `resets_at`. The plugin keeps the newest reading of the main limit, `limit_id` `codex` or none, among the lines it read for the period, names each window by its length, never by its place, and shows its share and when it resets in the local time. A window whose reset has passed says "Reset at" and no share, since the logs say nothing of it since; a window without a time of reset is shown with its share but never in the indicator, since nothing tells whether it reset. The reading is as old as the last response of Codex, and the panel says at what time it was read; a day without Codex has no reading. The limits of other buckets, the credits and the plan are not shown.

**Which day.** The day of the local time of the Mac, which the plugin reads from the host with `clock::now`. The last 7 days are today and the six before it; this month starts at the local midnight of its first day. Midnights are worked out with the offset of the local time now, so across a change of summer time the edges of the period are an hour off.

## What it sends, and to whom

Nothing. It asks for no host.

## Limits

Each call, for each period, lists at most 1 500 folders, reads at most 8 MiB in windows of 1 MiB, 400 windows and 100 000 lines that could hold an entry, and skips a line shorter than that unread, and a line longer than 1 MiB, which gives the total its `+`. When a limit stops it, a log cannot be read or a folder listed, the total gets its `+`, the chip "Some logs read in part" shows, the cost reads `≥`, and in the last 7 days and this month each day that began before the last change of a log left unread gets its `+`, and the days after it are whole. Codex compresses a log it has not touched for seven days into `.jsonl.zst`, which a plugin cannot read: such a log changed within the period makes it read in part the same way. A heavy month is read in part; today almost never is.

## Prices

Every figure below was read on 2 December 2026, 02:41 UTC, from the official page of OpenAI, [developers.openai.com/api/docs/pricing](https://developers.openai.com/api/docs/pricing), the Standard tables and the grouped table of specialized models, and nothing else. Dollars for each million tokens. A model is priced when its name, after anything before its last `/`, is the one below or the one below and a dated snapshot, such as `gpt-5-2025-08-07`. Long context is a prompt over 272 000 input tokens, as the page says.

| Model | Input | Cached input | Cache write, 30 minutes | Cache write, 12 hours | Output | Long context: input, cached input, writes, output |
|---|---|---|---|---|---|---|
| `gpt-6.2-astra` | 8 | 0.40 | 10 | 20 | 40 | 16, 0.80, 20 and 40, 60 |
| `gpt-6.2-sol`, `gpt-6.1-sol` | 2 | 0.10 | 2.50 | 5 | 10 | 4, 0.20, 5 and 10, 15 |
| `gpt-6-astra` | 10 | 1 | 12.50 | 25 | 50 | 20, 2, 25 and 50, 75 |
| `gpt-6.1-terra` | 1 | 0.05 | 1.25 | 2.50 | 5 | 2, 0.10, 2.50 and 5, 7.50 |
| `gpt-6-luna` | 0.10 | 0.01 | 0.125 | 0.25 | 0.50 | 0.20, 0.02, 0.25 and 0.50, 0.75 |
| `gpt-6-sol` | 2 | 0.20 | 2.50 | 5 | 10 | 4, 0.40, 5 and 10, 15 |
| `gpt-5.6-sol` | 5 | 0.50 | 6.25 | 12.50 | 30 | 10, 1, 12.50 and 25, 45 |
| `gpt-5.6-terra` | 2 | 0.20 | 2.50 | 5 | 12 | 4, 0.40, 5 and 10, 18 |
| `gpt-5.6-luna` | 0.20 | 0.02 | 0.25 | 0.50 | 1.20 | 0.40, 0.04, 0.50 and 1, 1.80 |
| `gpt-5.5` | 5 | 0.50 | none | none | 30 | 10, 1, none, 45 |
| `gpt-5.5-pro`, `gpt-5.4-pro` | 30 | none | none | none | 180 | 60, none, none, 270 |
| `gpt-5.4` | 2.50 | 0.25 | none | none | 15 | 5, 0.50, none, 22.50 |
| `gpt-5.4-mini` | 0.75 | 0.075 | none | none | 4.50 | |
| `gpt-5.4-nano` | 0.20 | 0.02 | none | none | 1.25 | |
| `gpt-5.3-codex`, `gpt-5.2` | 1.75 | 0.175 | none | none | 14 | |
| `gpt-5.2-pro` | 21 | none | none | none | 168 | |
| `gpt-5.1`, `gpt-5` | 1.25 | 0.125 | none | none | 10 | |
| `gpt-5-mini` | 0.25 | 0.025 | none | none | 2 | |
| `gpt-5-nano` | 0.05 | 0.005 | none | none | 0.40 | |
| `gpt-5-pro` | 15 | none | none | none | 120 | |
| `gpt-4.1` | 2 | 0.50 | none | none | 8 | |
| `gpt-4.1-mini` | 0.40 | 0.10 | none | none | 1.60 | |
| `gpt-4o` | 2.50 | 1.25 | none | none | 10 | |
| `gpt-4o-mini` | 0.15 | 0.075 | none | none | 0.60 | |
| `o3-pro` | 20 | none | none | none | 80 | |
| `o3` | 2 | 0.50 | none | none | 8 | |

"None" is a dash on the page: tokens of that kind, when a log has them, are left out of the cost, which reads `≥`. A cache write in the logs of Codex does not say whether it was for 30 minutes or 12 hours, so it is priced at 30 minutes and the cost reads `≥`. Not priced: `gpt-5-codex`, `gpt-5.1-codex`, `gpt-5.1-codex-max`, `gpt-5.2-codex` and every other model the page does not list; flex, batch, fast, background and regional processing. The list is updated by a pull request that reads the page again, as [the decision](../../documentation/decisions/prices.md) says.

## Not verified with real logs

The format comes from the open source code of Codex, at commit `b6743d7` of [openai/codex](https://github.com/openai/codex) on 1 December 2026: `RolloutLine` and `RolloutItem` in `codex-rs/history/src/lib.rs` and `rollout_payload.rs`, `TokenUsage`, `TokenUsageRecord`, `TokenCountEvent`, `RateLimitSnapshot` and `TurnContextItem` in `codex-rs/protocol/src/protocol.rs`, how the usage of the API becomes `TokenUsage` in `codex-rs/codex-api/src/sse/responses.rs`, the folders in `codex-rs/rollout/src/lib.rs` and `recorder.rs`, the name of a log in `rollout_file_name.rs` and the compression of cold logs in `compression.rs`. It was not checked against the logs of a real Codex: the tests use logs written by hand in that shape, `fixtures/current.jsonl` with records and `fixtures/former.jsonl` without, whose `originator` and `cli_version` say `handwritten`.

What was read in the code and what is assumed:

- Confirmed in the code: the folders, the name of a log, the three kinds of line, the fields of `usage`, that cached and cache written tokens are part of the input and reasoning part of the output, the fields of the limits, that the main limit is `codex`, and that a log is compressed after seven days without a change.
- Assumed: which release of Codex first writes `token_usage_record`; that a log holds the records of every response once it holds one, so a log continued across an upgrade of Codex is counted by its records alone, and the responses of its older part, which have only events, count nothing; that a forked thread copies the records of its parent with their thread, which the plugin skips, and that its `token_count` events in a log without records are copies that count once only when the original is read in the same call, so a fork made today of a thread of another day may count that history again in a version of Codex before records; that the limits in the logs are the latest Codex had, since the logs are written only when it works.

## Build, test and install

```sh
cargo build --package blossom-rollouts --target wasm32-unknown-unknown --release
cargo test --package blossom-rollouts
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system, and never read the logs of the Mac. To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_rollouts.wasm`, then turn on its files, or choose its folder.

## Trying it by hand

1. With Codex used today, add the plugin and turn on its files. Hover the ear: the chip says `Codex usage` and a total on today, and the most used limit when Codex read one today.
2. Open its panel: the limits, with the time they were read; compare them with `/status` in Codex, which shows the same windows. The projects should be the ones you worked in, and the models those you used.
3. Compare the tokens with the usage page of your OpenAI account or a tool that reads the same logs; the total should be close. A large difference means the format differs from what the code of Codex says.
4. Press "Last 7 days" and "This month": one meter per day; a `+` on a day means part of the logs of that day was not read.
