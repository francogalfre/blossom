# Releases

A Blossom plugin that shows the latest release, on GitHub, of up to three repositories named in its setting, by default the command line tools of three of the agents Blossom shows: Claude Code, Codex and Gemini CLI. It sends no credential and reads nothing on the Mac.

| Contribution | What it shows |
|---|---|
| Indicator | `Releases` and the newest of the three with its date, such as `Claude Code 2.1.333, 2026-11-30`; or `Rate limited`, `Needs the network`, `Nothing read`, `No repository` |
| Panel | One row per tool, with its repository, the date of its release and its version, a link to the latest release of each on GitHub once the network is on, and a button to read them again; a `No repository` chip when its setting names none |
| Command | `Refresh`, which reads the releases again and opens the panel |

## What it reaches

It asks for the network, with two hosts: `api.github.com`, which it reads, and `github.com`, which it never reads and only links to. A link of a plugin may open only a page of a host the plugin was granted, so the second host is what lets the panel offer `https://github.com/<owner>/<name>/releases/latest` for each repository, built from the repository it checked and nothing a server said; the user sees the whole address and opens it with a click. A grant from before it asked for `github.com` does not reach it: until the network is turned off and on again in the Plugins pane, its panel is refused and says it is unavailable. Its one setting, Repositories, names up to three repositories as `owner/name` separated by spaces, Claude Code, Codex and Gemini CLI by default; an entry that is not of that shape, an owner of letters, digits and hyphens and a name of letters, digits, `-`, `_` and `.`, is left out, so a value cannot lead anywhere but the releases of a repository on GitHub, and the host refuses any other host whatever the value. By default it reads three addresses, with no header but `accept: application/vnd.github+json`, asking for two headers of the answer back, `x-ratelimit-remaining` and `x-ratelimit-reset`:

| Tool | Address |
|---|---|
| Claude Code | `https://api.github.com/repos/anthropics/claude-code/releases/latest` |
| Codex | `https://api.github.com/repos/openai/codex/releases/latest` |
| Gemini CLI | `https://api.github.com/repos/google-gemini/gemini-cli/releases/latest` |

The host is fixed in the plugin; the setting only names repositories of the shape above, and nothing a server says adds to them. GitHub sees the address of the Mac and the user agent of Blossom, `blossom-plugin`, as for any request.

Of each answer it keeps two fields:

- `tag_name`, from its first digit, so `rust-v0.172.0` shows as `0.172.0`, in printable ASCII only, every other character a space; a version past 32 characters is unreadable, never cut into another;
- the first ten characters of `published_at`, shown as GitHub gives them, `2026-11-30`, and only when they are four digits, a hyphen, a month from 01 to 12, a hyphen and a day from 01 to 31. The indicator leaves the date out, and then the name, when they do not fit in its 32 characters.

Nothing else of the answer reaches the notch: not the name, not the notes, not a message of GitHub. An answer of 404 is `No release`, of 403 or 429 `Rate limited`, any other status, or a request that fails, `Unreachable`, and an answer that is not the JSON of a release, or is past 1 MiB, `Unreadable`.

**Which day.** It does not say how many releases are recent. It shows the newest of the three by the date GitHub gives, and that date as it is: the user compares it with today.

**How often.** Without an account GitHub answers 60 requests an hour from one address of the network, shared with everything else on that network that asks it without one. The plugin reads the three addresses, one after another, the first time it is asked for its indicator or its panel, and then again only after 30 more looks at its indicator, which peek asks about once a minute while it is open: three requests about every half hour, plus three for each `Refresh` and after a failed call, which loads the plugin again. Each request opens its own connection, about half a second on a usual network, so the three fit in the time a call gives them. When GitHub answers that it limits the requests, the plugin stops that reading at once, asks nothing more, and shows `Rate limited` until the next reading; it never retries by itself. When an answer says `x-ratelimit-remaining: 0`, it sends nothing more until the time of `x-ratelimit-reset`, read with the clock of the host, and believes a reset only up to an hour ahead, the window of GitHub, so a wrong one or a clock that is behind costs at most an hour, and shows `Rate limited` for what it did not read; so it stops before GitHub limits it, not after. What it read is kept only while its module is loaded: after it is turned off and on, granted again, after its setting changed, or after a failed call, it reads again on the next look.

Until the network is turned on in the Plugins pane of settings, it reaches nothing: the indicator says `Needs the network` and the panel says to turn it on.

## Build, test and install

```sh
cargo build --package blossom-releases --target wasm32-unknown-unknown --release
cargo test --package blossom-releases
```

The tests load the plugin through the real host with recorded answers and never reach the network. `fixtures/claude.json`, `fixtures/codex.json` and `fixtures/gemini.json` were read once from the addresses above with `curl`, without credentials, on 1 December 2026, and laid out by the formatter of the repository; from `codex.json` the 194 entries of `assets`, which the plugin does not read, were taken out to keep the file small. The hostile answers are written inside the tests and marked as such by their names: a rate limit whose message holds an address, a server that hangs, answers just under 1 MiB with thousands of assets, bodies past 1 MiB, broken JSON, redirects, tags that try to reorder or hide text, and dates that are not dates.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_releases.wasm`, then turn on its network.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Releases` and `Needs the network`.
2. Turn on its network and pick `Refresh` in the command bar: its panel opens with three rows, each with a version and a date that match the releases pages of the three repositories on GitHub.
3. Hover the ear again: the chip names the newest of the three with its date.
4. Pick `Refresh` many times in a row, more than 20: the panel says `Rate limited`; once GitHub says none is left, nothing is asked, `Refresh` included, until its reset time, and a 403 or a 429 stops a reading at once.
