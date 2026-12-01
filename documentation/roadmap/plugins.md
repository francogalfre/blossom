# Phase 9: plugins

## Goal

Someone adds a small thing to Blossom without a release of the app: a number worth glancing at, a command, a panel.

## The idea

A plugin contributes up to three things, and Blossom draws all of them. See [../decisions/contributions.md](../decisions/contributions.md), [../architecture/plugins.md](../architecture/plugins.md) for the host that exists today, and the design in [../design/panels.md](../design/panels.md).

| Contribution | Where it appears |
|---|---|
| An indicator | One chip at the foot of peek |
| Commands | A group in the command bar, under the plugin's name |
| A panel | Opened from one of its commands or from its indicator |

Start after phases 5, 6 and 7: plugins need the settings window, peek and the command bar.

## Out of scope

A registry or a store. Plugins that draw their own interface. Anything in the ear, and anything a plugin does by itself: toasts, opening panels, sounds.

## Tasks

### The contract

- Layers: protocol, plugin SDK, infrastructure.
- The plugin manifest says which contributions the plugin makes. Each one is an export the host calls: the indicator returns a label and a value; a command runs and may return a panel; a panel returns blocks. Blocks are the parts Blossom already has: a header, rows, chips, code and buttons. A plugin never returns markup, images or styles.
- Done when: the SDK lets an author write the three contributions, and a sample plugin with all three loads through the host.
- Built. The shapes, their version and their limits are in [../architecture/plugins.md](../architecture/plugins.md) and the choices in [../decisions/contract.md](../decisions/contract.md). The sample is `plugins/tally`. The host reads and checks the manifest; it calls the other exports with the next task.

### When the host calls a plugin

- Layers: application, infrastructure.
- Never by itself. The indicator is asked when peek opens, and not more often than an interval from the theme of timings; a command runs when the user picks it; a panel is asked when it opens. A plugin that takes too long is cut off and shown as unavailable.
- Done when: a plugin that never answers cannot stall peek or the command bar, and tests cover the timeout.
- Built in the core. The rule is in the application layer and the host carries it out, see [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/asking.md](../decisions/asking.md). The interval is the app's to time: it reports a signal, which the interface adds with the strip of indicators.

### Permissions

- Layers: application, infrastructure, bridge.
- A plugin starts in the sandbox that exists today: no network, no files, no clipboard. Each capability is a host function the manifest asks for and the user grants per plugin in settings. A capability that was not granted is not linked into the plugin.
- Done when: a plugin that asks for the network gets none until the user turns it on, and turning it off takes effect on the next call.
- Built in the core, for the network and for files: see [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/permissions.md](../decisions/permissions.md). The clipboard is not built. The switches are in the Plugins pane, one per capability of each plugin, off until the user turns one on.

### Installing and managing

- Layers: infrastructure, presentation.
- Plugins live in one folder under Application Support. Settings gains a Plugins pane that follows the Agents pane: a list with the plugin's tile, name and what it asks for, a switch, and a way to add one from a file.
- Done when: adding, turning off and removing a plugin work without restarting, and a plugin that fails to load says why.
- The core is built: the folder, the list of plugins with their status in every snapshot, the settings in the configuration file, and the intents that turn a plugin on and off, add one from a file and remove one. See [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/installation.md](../decisions/installation.md).
- The Plugins pane is built: the tile, the name and what each plugin asks for, a switch, "Remove", "Add plugin" with the file panel of the system, one switch per capability with its hosts or its paths in sight, and a sentence for each kind of failure with its detail. What the design does not give is in "Built choices" of [../design/tokens.md](../design/tokens.md), and the provisional decisions under "Provisional decisions" in [README.md](README.md#provisional-decisions).
- The pane was rendered off screen in both themes and compared with the design of the Agents pane, its model has tests, and a test drives the real core through the bridge: add the sample from a file in a temporary folder, turn it off, add the probe, grant and revoke its network, remove the sample. Not tried by hand with a pointer or a keyboard. Left to try, with `BLOSSOM_CONFIGURATION` naming a file in a folder of your own: "Add plugin" opens the panel of the system over the window and adds the file picked, a sample built with the command of Writing a plugin, without a restart; the switch turns it off and on; "Remove" takes it away and deletes it from the `plugins` folder beside that file; a plugin that asks for the network shows its hosts with the switch off, and its `fetch` is refused until the switch is on; a file that is not a module is refused under the list with why; every switch and button is reached with `Tab` and read by VoiceOver with its plugin, its capability and its hosts or paths.

### Drawing the contributions

- Layers: presentation, theme.
- The indicator strip at the foot of peek, the plugin's group in the command bar, and a panel built from blocks, each as the design specifies.
- Done when: the sample plugin's three contributions look like the rest of Blossom and use no value outside the theme.
- The group of each plugin in the command bar is built, after "Waiting for you", with its commands, "Open its panel" and the tile of the plugin on every result. The core has reducer tests for the group, for asking the plugin only when the bar offers the command and for opening the panel from the bar; it was rendered off screen by the same script as the rest. Left to try by hand: open the bar with the shortcut, type "tally", pick "Add one" with the arrows and `↩`, open the bar again and pick "Open its panel", and check that the count went up.
- The strip of indicators is built at the foot of peek, with the signal that ages them 60 seconds after they were asked. It was rendered off screen with chips that wrap, by a script kept out of the repository, and the model has tests; not tried by hand in peek with a pointer. Left to try by hand: with the sample on and counted at least once, hover the ear and see its chip under the sessions; click it and see its panel; within a minute peek does not ask again, after it does.
- The plugin panel is built: a form of the panel of the notch with the frame of every panel, the name of the plugin as its caption, the tile at 28 with a title and a secondary line, and only rows, chips, a code block and buttons. What opens and closes it is in [../architecture/plugins.md](../architecture/plugins.md). It was rendered off screen with the four blocks, loading and unavailable, by a script kept out of the repository, its model has tests and its rules have reducer tests; not tried by hand with a pointer. Left to try by hand: open it, press its buttons with the pointer and with `↑`, `↓` and `↩` after the pointer armed it, close it with `esc` and by leaving it, and check that a double click that opened it does not press a button.

### Listing a folder

- Layers: protocol, plugin SDK, infrastructure.
- A plugin granted a folder lists what it holds, one level at a time, with the kind, the size and the time of each entry, so it can walk a folder and read only what it needs within its call.
- Built: the host function `list`, `files::entries` in the SDK, and the probe tries it inside and outside its grant. See [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/listing.md](../decisions/listing.md).
- `read` also takes a window of a file of any size, so a plugin reads the end of a large log; see [../decisions/windows.md](../decisions/windows.md).

### Testing a plugin

- Layers: infrastructure, plugin SDK.
- An author tests a plugin through the real host, with a home folder of the test and recorded answers for the network, without reaching either for real.
- Built: `sdks/harness`, and the host takes its network as a value. `Recorded::waiting` answers after a wait, to test a slow server. See "Build note" in [../architecture/plugins.md](../architecture/plugins.md).
- Every plugin passes one battery of rules, `blossom_harness::conforms`, in one test: it answers without a grant and says something, every answer is accepted with hostile files and servers and within the time of a call, it asks no host its manifest does not list, it reads no hidden file or file outside its manifest, and it sends what it read only to the hosts it declares. Built, with three plugins that must fail it; see [../decisions/conformance.md](../decisions/conformance.md). It found that `plugins/usage` read a log in a hidden folder and could spend its call on a log of short lines; both are fixed.

### The first plugins

- Layers: plugins.
- Plugins worth installing, each in its folder under `plugins/`, built and tested by `bun run build` and `bun run test`, with a short README that says what it reads.
- `plugins/status`: the state of the public status pages of GitHub, Claude and OpenAI, with the network granted for exactly those three hosts. Built; its fixtures were read once from the real pages.
- `plugins/branch`: the branch of the repository the user links at `~/.config/blossom/branch`, read from `.git/HEAD` with files granted for that path only. Built; tested with fixtures, and tried once by hand on a real checkout, which showed its branch, and on a real linked worktree.
- `plugins/todos`: the `TODO` and `FIXME` marks of the folder the user links at `~/.config/blossom/todos`, walked with `list` inside limits of folders, files, bytes and depth. Built; tested with fixtures, and tried once by hand on this repository.
- `plugins/usage`: the tokens Claude Code used on the day it last wrote a log, in UTC, by project, read from `~/.claude/projects` and `~/.config/claude/projects` back from the end of each log. Built against the format the open source `ccusage` reads, tested with logs written by hand in that shape; not tried against real logs; see its README.

### The second plugins

- Layers: plugins.
- More plugins worth installing, with the same rules as the first: they describe and Blossom draws, ask for only what they need, say what they miss, show text read from a file or a server only through `text::line`, and use no credential.
- `plugins/manifest`: the kind, the name and the version of the project the user links at `~/.config/blossom/manifest`, read from its `package.json`, `Cargo.toml` or `pyproject.toml`, with files granted for those three files only. Built; tested with manifests written by hand.
- `plugins/releases`: the latest release on GitHub of Claude Code, Codex and Gemini CLI, with the network granted for `api.github.com` only, read at most every 30 looks at its indicator and on Refresh, and stopped at once by a rate limit. Built; its fixtures were read once from the real API.
- `plugins/news`: the headlines of the front page of Hacker News with their points, with the network granted for `hacker-news.firebaseio.com` only; three requests a look, two stories at a time; every headline passes through `text::line`. Built; its fixtures were read once from the real API, and hostile headlines are tested.
- `plugins/outdated`: how many direct dependencies of the project the user links at `~/.config/blossom/outdated` are a major version behind on npm, the first plugin that asks for both capabilities: files for that `package.json` only, the network for `registry.npmjs.org` only. It sends only plain names with no scope whose range is one plain version, three at most in a call. Built; the answers of npm in its fixtures were read once from the real registry, the project is written by hand.

### Starting a plugin

- Layers: plugin SDK, scripts.
- `bun run plugin <name>` writes `plugins/<name>` from a template that builds, passes the lint and the battery, with its manifest, its README with every section and its tests.
- Built: `scripts/plugin.ts` and `sdks/template`, a crate of the workspace so its build, lint and battery run with the plugins. The guide starts there.

### The guide

- Layers: documentation.
- How to write a plugin from start to end with the SDK, with `plugins/status` as the example: the crate, the manifest, the contributions and their blocks, text, permissions, limits, testing through the host and installing from settings.
- Built: [../plugins.md](../plugins.md), linked from the map of the documentation, from contributing and from `sdks/plugin`.
- It takes `plugins/manifest` as its second example, for files, and says to ask for the files rather than the folder when a plugin knows them, how a link at a granted file is followed, that an answer of the network has no headers, how to budget requests without a clock, that a grant leaves a chip as it was until it ages, how the harness answers and tests a slow server, and how to write a hostile character in a test.

### The index of the plugins

- Layers: plugin SDK, scripts.
- One file says what every plugin of the repository is and asks for, written from the plugins themselves, so a reader and a future store never trust a list kept by hand.
- Built: `bun run index` loads each plugin under `plugins/` that has a README through the harness and writes `plugins/index.json`, with its name, its description, the hosts and paths its manifest asks for, what it declares it reads hidden and sends, its indicator, commands and panel, and whether its tests run the battery; `scripts/index.ts` writes the table of `plugins/README.md` from that file. The lint of each plugin fails when its entry is out of date, the lint of the repository when the table or the list of folders is, and `cargo run --package blossom-harness --bin index -- --check` checks every entry against the plugins, so an entry edited by hand is caught where it runs. Whether its tests run the battery means that a test of the plugin calls `blossom_harness::conforms`; that the battery passed is what the run of those tests says. `plugins/tally`, the sample of the contract, has no README and is not listed.

### Contributing a plugin

- Layers: documentation.
- What the project accepts from a plugin, what a person checks that the battery cannot, and the description of its pull request.
- Built: "Contributing a plugin" in [../plugins.md](../plugins.md), linked from `plugins/README.md` and from contributing.

### Publishing the index

- Layers: scripts, CI, infrastructure, bridge, presentation.
- Specified, not built: it is distribution, and a registry or a store is out of scope of this phase. Today a user builds a plugin and adds the file.
- **What is published.** For each release of the plugins, a workflow builds every module optimized for `wasm32-unknown-unknown` on Linux, runs the tests of each, the battery included, and publishes only the plugins that passed, beside one `index.json` with what `plugins/index.json` holds and, for each plugin, its `logo` as its manifest gives it, `version`, the `url` of its module, its `size` in bytes, its `sha256`, the hash of the module in hexadecimal, and `passed`, true only for a module whose battery passed in that run. The index carries a `sequence`, a number that grows with every publication, and `revoked`, the hashes of modules withdrawn. The file is signed with Ed25519: a detached signature of its bytes, `index.json.sig`. The key signs outside the automatic runs, in a job that waits for a person of the project to approve it, and its public half ships inside Blossom. A module is trusted only through the index that names its hash, and an index only through its signature.
- **What Blossom checks.** It reads the index only when the user opens a list of plugins to add, checks the signature against the key it ships and refuses the whole index otherwise, and refuses an index whose `sequence` is lower than the highest it has accepted, so an older index cannot be served again; downloads a module only when the user picks it; and refuses it unless its size and its hash are those of the index and not revoked, before the host inspects it as it inspects any file. Nothing is downloaded or updated by itself. An installed plugin whose hash an accepted index revokes is said to be withdrawn in the Plugins pane, and left to the user to remove.
- **What the user sees before adding.** The name, the tile and the description of the index, the hosts and the paths it will ask for, written out as the Plugins pane writes them, what it declares it reads hidden and sends and to whom, its contributions, whether it passed the battery, the size of the module and a link to its README; and after adding, the plugin off and every capability off, as for a file added by hand. A plugin whose manifest, once loaded, asks for more than its entry of the index said is refused.
- **Open.** Who holds the key, who approves a publication and how the key is rotated; whether a plugin from outside this repository can be listed, which needs a review of it by the project; how a version newer than the one installed is offered. These are questions for the maintainer.
- Done when: a workflow publishes a signed index and its modules, Blossom lists them, refuses an index with a bad signature and a module with a bad hash, and the user adds one with nothing granted.

### Folders the user picks

- Layers: protocol, application, infrastructure, bridge, presentation.
- Specified, not built. Today a manifest names fixed paths, and a plugin that should look at a folder of the user's choice asks for one fixed path where the user puts a link.
- The manifest gains, next to `paths`, an optional `folders`: a list of names the plugin gives the folders it needs, such as `{ "folders": [{ "name": "repository", "title": "Repository" }] }`. An older Blossom ignores the key, so the manifest keeps its version, and the plugin still works through its fixed paths.
- The Plugins pane shows a button per folder, "Choose…", which opens the panel of the system for one folder under the home folder. The core stores the folder picked under `grants.folders` of the plugin, by its name, as `~/…`, and revoking forgets it.
- The plugin reads and lists inside it by its name: `{ "path": "@repository/.git/HEAD" }`. The host replaces the name with the folder stored, and applies the rules of `read` and `list` to the result, so the plugin never learns where the folder is.
- Done when: a plugin that asks for a folder by name reads nothing until the user picks one, reads inside it once picked, and nothing once revoked; the pane shows the folder picked; the tests of the host cover a name that was not picked, `..` after the name, and a link out of the folder.

### The headers of an answer

- Layers: protocol, plugin SDK, infrastructure.
- Specified, not built. An answer of `fetch` is a status and a body, so a plugin cannot read what a service says in its headers, such as how many requests it has left: `plugins/releases` stops at the first 403 or 429 of GitHub instead of reading `x-ratelimit-remaining`.
- The request gains an optional `answerHeaders`: the names, lowercase, of the headers the plugin wants back, 16 at most, `{ "url": "…", "answerHeaders": ["x-ratelimit-remaining"] }`. The answer gains `headers`, those of them the server sent, each value one line of 256 characters at most, and never `set-cookie`, which a plugin has no use for and which can carry what identifies the user. An older Blossom ignores the key and answers without `headers`, so the version stays; `NetworkResponse` of the SDK gains the field, empty when it is missing.
- A request that asks for `set-cookie`, for more than 16 names or for a name that is not lowercase letters, digits and hyphens is refused as `not_allowed`, so a plugin learns its mistake. A value past 256 characters, or with a character that is not visible ASCII or a space, is left out of `headers`, never cut. A header the server sends several times keeps its first value. The SDK gains `network::get_answering(url, headers, names)`; `network::get` stays as it is.
- Done when: `plugins/releases` reads how many requests it has left and stops before GitHub limits it; the tests of the host cover a header not asked for, `set-cookie` asked for, a value too long, and more than 16 names.

## Open questions

| Question | Why it matters |
|---|---|
| Which plugin does Blossom ship as the example? A token usage indicator is the obvious one. | The sample proves the contract. Built provisionally as a count, `plugins/tally`: usage is read from the files of the user's agents. |
| May a plugin's indicator carry a state color? | Today only sessions do. Built without one, provisionally. |
