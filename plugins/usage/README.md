# Usage

A Blossom plugin that adds up the tokens Claude Code used today, from the logs Claude Code writes on the Mac, by project.

| Contribution | What it shows |
|---|---|
| Indicator | `Usage` and the total of today, such as `1.2M today`, with `+` when it could read only part of the logs; or `Not granted`, `No logs` |
| Panel | Today's date, one meter per project with its tokens and its share of the tokens of the day, the 20 that used most, and chips with the input, output, cache written and cache read tokens |

It has no command: the panel reads again each time it opens, and the indicator each time peek asks for it.

## What it reads

It asks to read files under two paths, and one folder you may choose, and nothing else:

- `~/.claude/projects`
- `~/.config/claude/projects`
- `projects`, the projects folder of Claude Code, which you choose in the Plugins pane of settings when Claude Code keeps its logs somewhere else.

Claude Code writes one log per session there, `projects/<project>/<session>.jsonl`, and the logs of its subagents in folders under the session. A folder or a file whose name starts with a dot is never listed into or read. The plugin reads nothing until you turn on its files, or choose its folder, in the Plugins pane of settings; either is enough. The logs of Codex are read by another plugin, [`rollouts`](../rollouts/README.md), with grants of its own.

**Another configuration folder.** Claude Code keeps its logs under `projects` of the folder named by the variable `CLAUDE_CONFIG_DIR` when it is set, see [where transcripts are stored](https://code.claude.com/docs/en/sessions#where-transcripts-are-stored). A plugin cannot read the variables of your shell, so under Usage press "Choose…" next to "Projects folder of Claude Code" and pick `projects` inside that folder, such as `~/.claude-work/projects`. Choose that `projects` folder, not the configuration folder above it: a folder you choose lets the plugin read every file in it, and the configuration folder also keeps your settings and the history of your prompts. Blossom only keeps a folder under your home folder, so a configuration folder outside it cannot be read. With several configuration folders, choose the one you use most; the plugin reads one chosen folder. A log reached both by a path and by the chosen folder, when you choose `~/.claude/projects` itself, counts once.

**If you granted it before.** The two paths have not changed, so nothing of a grant is cut, and where Blossom keeps the grant of a module that asks for more, the paths stay granted and read the same logs. The folder is new and is never granted by the grant of the paths: nothing is chosen until you choose it. Adding this build over an earlier one with "Add plugin", or updating it from the catalog, starts it with nothing granted, as for any plugin added over another: turn on its files again, and choose its folder if your logs live elsewhere.

Each line of a log is one JSON object. The plugin keeps only the lines that carry `message.usage`, and of each only:

- `timestamp`, to keep the lines of the day;
- `message.usage`: `input_tokens`, `output_tokens`, `cache_creation_input_tokens` and `cache_read_input_tokens`, added together as the total;
- `message.id` and `requestId`, to count once a response Claude Code writes on several lines. Those lines can carry counts that grow while the response streams, so of each kind of token it keeps the largest any line of the response gives, in whatever order it reads them;
- the last folder of `cwd`, as the name of the project, or the last word of the name of the folder of the log when there is none.

It never keeps or shows what was said: no prompt, no answer, no tool, no path but the last folder of a project. A name is shown in printable ASCII only, every other character a space: `café` shows as `caf`, and a name with no ASCII at all as "A project with no readable name".

**Which day.** Today, in the local time of the Mac, which the plugin reads from the host with `clock::now`, see [the decision](../../documentation/decisions/clock.md). A line counts when its `timestamp`, which Claude Code writes in UTC, falls between the local midnight that began today and the next one. On a day you have not used Claude Code the total is `0 today`. The midnight is worked out with the offset of the local time now, so on the two days a year summer time starts or ends the day it counts is an hour off at its start.

**What it costs.** It lists every project first and then the folders under them, up to 1 500 folders and three levels under a project; a folder of more than 4 096 entries cannot be listed and is left out with a `+`. It reads only the logs written since that midnight, newest first. A log is read back from its end, one window of 1 MiB at a time, until a line from before that midnight; at most 8 MiB, 400 windows and 100 000 lines that could hold a record in one look, a line shorter than that being skipped unread, which at its worst took about a tenth of a second in a release build of the host. When a limit stops it, a log cannot be read, or a folder cannot be listed, the total gets its `+` and the panel says the logs were read in part. A line longer than 1 MiB is skipped, and the total gets its `+`, since that line could hold a response.

## Not verified with real logs

The format comes from the open source code of `ccusage`, which reads the same logs, and was not checked against logs of a real Claude Code: the tests use logs written by hand in that shape, in `fixtures`. Lines that wrap a response of a subagent in `data.message.message` are not counted, since the subagent writes the same response in its own log, which is counted; the totals can differ slightly from those of `ccusage`. That a response can repeat on several lines with output that grows, the first lines holding a count taken before it was written, comes from a [report to `ccusage`](https://github.com/ryoppippi/ccusage/issues/888) and from the [documentation of the Agent SDK](https://code.claude.com/docs/en/agent-sdk/cost-tracking), which says the messages of one response share its identifier and its first count of output; `fixtures/streaming.jsonl` is a response of three such lines, written by hand. When no line of a response holds more than that first count, its output is counted short, and the log does not say by how much. That `CLAUDE_CONFIG_DIR` moves the logs to `projects` of its folder comes from the documentation of Claude Code linked above, and was not tried. To check it on your Mac, see "Checking it by hand" below.

## Build, test and install

```sh
cargo build --package blossom-usage --target wasm32-unknown-unknown --release
cargo test --package blossom-usage
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system, and never read the logs of the Mac.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_usage.wasm`, then turn on its files, or choose its folder, or both.

## Checking it by hand

With Claude Code used today and the plugin on and granted, hover the notch: the chip says `Usage` and a total on today. Then compare with the row of today in `bunx ccusage daily`, which counts the same tokens in the days of the local time. The totals should be close, and the projects in the panel should be the ones you worked in. A version of `ccusage` that keeps the first line of a response, as those before the fix of the report above did, shows less output than the plugin.

With a second configuration folder, start Claude Code once with `CLAUDE_CONFIG_DIR` set to it, such as `CLAUDE_CONFIG_DIR=~/.claude-work claude`, and send a prompt. Under Usage in the Plugins pane, press "Choose…" and pick `~/.claude-work/projects`: the total of today grows by what that session used, and its project shows in the panel. Compare with `CLAUDE_CONFIG_DIR=~/.claude-work bunx ccusage daily`. Then choose `~/.claude/projects` itself as the folder: the total does not change.
