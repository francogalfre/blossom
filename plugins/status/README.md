# Status

A Blossom plugin that says whether the services a developer depends on are working, from their public status pages. It sends no credential and reads nothing on the Mac.

| Contribution | What it shows |
|---|---|
| Indicator | `Status` and `All operational`, how many services have an incident, how many could not be read, how many are in maintenance, or `Needs the network` |
| Panel | One row per service, with its page and its state in words and as the state Blossom draws, the green check for Operational and the red cross for an incident; once the network is on, a link to each status page, `https://www.githubstatus.com`, `https://status.claude.com` and `https://status.openai.com`, which opens only when the user picks it; and a button to read them again |
| Command | `Refresh`, which reads the pages again and opens the panel |

## What it reaches

It asks for the network, with exactly these hosts, and nothing else:

| Service | Page it reads |
|---|---|
| GitHub | `https://www.githubstatus.com/api/v2/status.json` |
| Claude | `https://status.claude.com/api/v2/status.json` |
| OpenAI | `https://status.openai.com/api/v2/status.json` |

Each page answers with a JSON object whose `status.indicator` is `none`, `minor`, `major`, `critical` or `maintenance`. The plugin keeps only that word and says it in its own words: Operational, Degraded, Partial outage, Major outage or Maintenance. The description a page writes is never shown, so nothing a page says reaches the notch. A page that cannot be reached, answers with another status than 200, is past 1 MiB or cannot be read shows Unreachable, Unreadable or Unknown state, and the plugin still answers.

Until the network is turned on in the Plugins pane of settings, it reaches nothing: the indicator says `Needs the network` and the panel says to turn it on.

It reads the three pages, one after another, when peek asks for its indicator and it is stale, and when the user picks `Refresh`. A page that does not answer costs the time of the call less a quarter of a second, which the host keeps for the plugin to answer, and leaves the pages after it Unreachable for that look. The panel shows what the last reading found, and reads them only if nothing was read yet.

## Build, test and install

```sh
cargo build --package blossom-status --target wasm32-unknown-unknown --release
cargo test --package blossom-status
```

The tests load the plugin through the real host with recorded answers and never reach the network. `fixtures/github.json`, `fixtures/claude.json` and `fixtures/openai.json` were read once from the pages above on 1 December 2026, and laid out by the formatter of the repository; `fixtures/incident.json` and `fixtures/outage.json` are written by hand in the same shape.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_status.wasm`. It is added as `blossom-status`, on. Turn on its network to let it read the pages.
