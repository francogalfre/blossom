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

A registry or a store. Plugins that draw their own interface. Anything in the ear, and anything a plugin does by itself: opening panels, and toasts and sounds other than the alert of a plugin the user granted Alerts, which version 2 of the contract adds; see [../decisions/alerts.md](../decisions/alerts.md).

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
- `plugins/branch`: the branch of the repository the user chooses in settings, read from `.git/HEAD` inside that folder only. Built; tested with fixtures. Tried once by hand, with the link it used before, on a real checkout, which showed its branch, and on a real linked worktree; with a chosen folder it was not tried by hand.
- `plugins/todos`: the `TODO` and `FIXME` marks of the folder the user chooses in settings, walked with `list` inside limits of folders, files, bytes and depth. Built; tested with fixtures, and tried once by hand on this repository.
- `plugins/usage`: the tokens Claude Code used today, in the last 7 days and this month, in the local time, by project, by model and by day, with their cost at the list prices of Anthropic and the date of those prices, read from `~/.claude/projects`, `~/.config/claude/projects` and a `projects` folder the user may choose, for a configuration folder of its own, back from the end of each log. Built against the format the open source `ccusage` reads, tested with logs written by hand in that shape; not tried against real logs; see its README.
- `plugins/rollouts`, shown as Codex usage: the same for Codex, at the list prices of OpenAI, with the limits of the plan as the last response of Codex read them, from `~/.codex/sessions`, `~/.codex/archived_sessions` and a `sessions` folder the user may choose. A plugin of its own, so each tool is a grant of its own and a call of its own. Built against the open source code of Codex, tested with logs written by hand in that shape; not tried against real logs; see its README. The two share `sdks/ledger`, which reads the logs, keeps the calendar, prices and draws the panel.

### The second plugins

- Layers: plugins.
- More plugins worth installing, with the same rules as the first: they describe and Blossom draws, ask for only what they need, say what they miss, show text read from a file or a server only through `text::line`, and use no credential.
- `plugins/manifest`: the kind, the name and the version of the project the user links at `~/.config/blossom/manifest`, read from its `package.json`, `Cargo.toml` or `pyproject.toml`, with files granted for those three files only. Built; tested with manifests written by hand.
- `plugins/releases`: the latest release on GitHub of up to three repositories named in its setting, Claude Code, Codex and Gemini CLI by default, with the network granted for `api.github.com` only, read at most every 30 looks at its indicator and on Refresh, stopped at once by a rate limit, and before it once GitHub says none is left. Built; its fixtures were read once from the real API.
- `plugins/news`: the headlines of the front page of Hacker News with their points, with the network granted for `hacker-news.firebaseio.com` only; three requests a look, two stories at a time; every headline passes through `text::line`. Built; its fixtures were read once from the real API, and hostile headlines are tested.
- `plugins/outdated`: how many direct dependencies of the project the user links at `~/.config/blossom/outdated` are a major version behind on npm, the first plugin that asks for both capabilities: files for that `package.json` only, the network for `registry.npmjs.org` only. It sends only plain names with no scope whose range is one plain version, three at most in a call. Built; the answers of npm in its fixtures were read once from the real registry, the project is written by hand.
- `plugins/breaks`: reminders of version 2 in JavaScript, every 50 minutes by default, 1 to 240 in its settings, only within `09:00-18:00` or the hours of its setting, read strictly as `HH:MM-HH:MM` on one day with a chip when it falls back; a break outside the hours moves to one interval after the next opening, and falls a minute before closing when the hours are shorter than the interval; Snooze puts the next off 10 minutes within the hours and Skip lets the next pass in silence; its alerts alternate standing up and resting the eyes; it keeps its schedule in a small text and starts fresh from one it cannot read; it reaches no host and no file
- `plugins/focus`: a pomodoro of version 2 in JavaScript, focus 25, break 5 and a long break of 15 after every fourth focus by default, each 1 to 240, 60 or 120 minutes in its settings, going on by itself or waiting for Start; its indicator is the segment with a timer Blossom counts down, its alarm is the end of the segment, clamped to 60 seconds and a day ahead, and its alert says what ended and what comes; it keeps the segment and the pomodoros of the local day in about 150 bytes, starts fresh from a kept text it cannot read, and after a restart goes on by one segment at most and announces only the latest end; it reaches no host and no file
- `plugins/coins`: the price and the change over 24 hours of up to ten coins of its setting, in the currency of another, from the public API of CoinGecko, with the network granted for `api.coingecko.com` only; one request a look, kept for a minute, and none for five minutes after a 429. The first plugin of the repository in JavaScript. Built; its recorded answer is written by hand from the example of the documentation of CoinGecko, and hostile answers and settings are tested. Not tried by hand, see [checks.md](checks.md).
- `plugins/weather`: the weather now, today and the next three days in the city of its setting, in celsius or fahrenheit, from the forecast and geocoding APIs of Open-Meteo, with no key, the network granted for `api.open-meteo.com` and `geocoding-api.open-meteo.com`, and `open-meteo.com` for the link of its attribution only. It looks a city up once, reads the forecast at most every ten minutes, and sends nothing for five minutes after a failure and fifteen after a 429; without a city it sends nothing and never guesses one. Written in JavaScript. Built; its recorded answers are written by hand from the documentation of Open-Meteo, and hostile answers and settings are tested. Not tried by hand, see [checks.md](checks.md).
- `plugins/clocks`: the time in up to six cities of its setting, with summer time counted, the date when it is not the date of the Mac and how far each is from it. QuickJS-NG has no `Intl`, so it asks Open-Meteo where each city is and the offset of its zone, at most two cities and one request of offsets a look, and the offsets again when they are three hours old; the network is granted for `geocoding-api.open-meteo.com`, `api.open-meteo.com` and `open-meteo.com`, the last only for the links of its attribution. In JavaScript. Built; its fixtures are written by hand in the shape of answers read once with `curl`, and hostile answers and settings are tested. Not tried by hand, see [checks.md](checks.md).
- `plugins/countdown`: how long until a date of its setting, named by another, in days of the calendar of the Mac, then hours and minutes on the last day, or how long since it passed; a date without a zone is read in the local time of the Mac that `now` tells. It asks for nothing. In JavaScript. Built; tested on dates written by hand, hostile dates and names. Not tried by hand, see [checks.md](checks.md).

### The time

- Layers: protocol, plugin SDK, infrastructure, harness.
- A plugin reads the time with the host function `now`, which needs no permission: whole seconds since 1970 in UTC and the offset of the local time.
- Built: `now`, `clock::now` in the SDK, a clock that stands still in `sdks/harness`, and `plugins/usage` counts today. The probe reads it without a grant. See [../decisions/clock.md](../decisions/clock.md).

### Starting a plugin

- Layers: plugin SDK, scripts.
- `bun run plugin <name>` writes `plugins/<name>` from a template that builds, passes the lint and the battery, with its manifest, its README with every section and its tests.
- Built: `scripts/plugin.ts` and `sdks/template`, a crate of the workspace so its build, lint and battery run with the plugins. The guide starts there.

### The guide

- Layers: documentation.
- How to write a plugin from start to end with the SDK, with `plugins/status` as the example: the crate, the manifest, the contributions and their blocks, text, permissions, limits, testing through the host and installing from settings.
- Built: [../plugins.md](../plugins.md), linked from the map of the documentation, from contributing and from `sdks/plugin`.
- It takes `plugins/manifest` as its second example, for files, and says to ask for the files rather than the folder when a plugin knows them, how a link at a granted file is followed, how to ask for the headers of an answer, how to budget requests, that a grant makes a chip stale, how the harness answers and tests a slow server, and how to write a hostile character in a test.

### The index of the plugins

- Layers: plugin SDK, scripts.
- One file says what every plugin of the repository is and asks for, written from the plugins themselves, so a reader and a future store never trust a list kept by hand.
- Built: `bun run index` loads each plugin under `plugins/` that has a README through the harness and writes `plugins/index.json`, with its name, the language it is written in, its description, the hosts its manifest asks for and those it sends to, the paths, the folders it asks the user to choose and the keys of its settings, the hidden paths it declares it reads, its indicator, commands and panel, and whether its tests run the battery; `scripts/table.ts` writes the table of `plugins/README.md` from that file. The lint of each plugin fails when its entry is out of date, the lint of the repository when the table or the list of folders is, and `bun run index -- --check` checks every entry against the plugins, the table and the format of the file without writing anything, so an entry edited by hand is caught where it runs. Whether its tests run the battery means that a test of the plugin calls `blossom_harness::conforms`; that the battery passed is what the run of those tests says. `plugins/tally`, the sample of the contract, has no README and is not listed.

### Contributing a plugin

- Layers: documentation.
- What the project accepts from a plugin, what a person checks that the battery cannot, and the description of its pull request.
- Built: "Contributing a plugin" in [../plugins.md](../plugins.md), linked from `plugins/README.md` and from contributing.

### Publishing the index

- Layers: scripts, CI, infrastructure, bridge, presentation.
- Completed in [catalog.md](catalog.md), with the decision in [../decisions/catalog.md](../decisions/catalog.md). Built: the format in `crates/protocol/src/catalog`, the checks of the signature and of an index in `crates/infrastructure/src/catalog`, the tool `apps/catalog` behind `bun run catalog`, and the workflow that builds, signs and deploys it to GitHub Pages on every merge. Not published yet: the environment, its secret and Pages are the maintainer's to set up. What follows is the outline it completes; where it differs, catalog.md holds: the signature is `index.sig`, an entry carries no address of its module, a build in which a plugin fails is not published at all, and a module of the catalog is installed off.
- **What is published.** For each release of the plugins, a workflow builds every module optimized for `wasm32-unknown-unknown` on Linux, runs the tests of each, the battery included, and publishes only the plugins that passed, beside one `index.json` with what `plugins/index.json` holds and, for each plugin, its `logo` as its manifest gives it, `version`, the `url` of its module, its `size` in bytes, its `sha256`, the hash of the module in hexadecimal, and `passed`, true only for a module whose battery passed in that run. The index carries a `sequence`, a number that grows with every publication, and `revoked`, the hashes of modules withdrawn. The file is signed with Ed25519: a detached signature of its bytes, `index.json.sig`. The key signs outside the automatic runs, in a job that waits for a person of the project to approve it, and its public half ships inside Blossom. A module is trusted only through the index that names its hash, and an index only through its signature.
- **What Blossom checks.** It reads the index only when the user opens a list of plugins to add, checks the signature against the key it ships and refuses the whole index otherwise, and refuses an index whose `sequence` is lower than the highest it has accepted, so an older index cannot be served again; downloads a module only when the user picks it; and refuses it unless its size and its hash are those of the index and not revoked, before the host inspects it as it inspects any file. Nothing is downloaded or updated by itself. An installed plugin whose hash an accepted index revokes is said to be withdrawn in the Plugins pane, and left to the user to remove.
- **What the user sees before adding.** The name, the tile and the description of the index, the hosts and the paths it will ask for, written out as the Plugins pane writes them, what it declares it reads hidden and sends and to whom, its contributions, whether it passed the battery, the size of the module and a link to its README; and after adding, the plugin off and every capability off, as for a file added by hand. A plugin whose manifest, once loaded, asks for more than its entry of the index said is refused.
- **Answered by the maintainer.** The maintainer holds the key, which continuous integration uses to sign each publication once a pull request is merged, since December 2026, so his review of the pull request approves it; the catalog lists only plugins of this repository, merged by pull request; it is browsed and added from settings only. Provisional, for him to confirm: how the key is rotated and how a newer version is offered, as catalog.md specifies.
- Done when: a workflow publishes a signed index and its modules, Blossom lists them, refuses an index with a bad signature and a module with a bad hash, and the user adds one with nothing granted.

### Folders the user picks

- Layers: protocol, application, infrastructure, bridge, presentation.
- Built, see [../decisions/folders.md](../decisions/folders.md): `folders` in the manifest and the SDK, the intents `chooseFolder` and `forgetFolder`, the host that settles what was picked and reads `@name/…`, `grants.folders` in the configuration file, a button "Choose…" and "Forget" per folder in the Plugins pane with the path kept and why a pick was refused, and `plugins/branch` and `plugins/todos` moved to it. The tests of the host cover a name that was not chosen, `..` after the name, a link out of the folder, the home folder, a folder outside it and a link that leads out of it when it is picked; the core is driven from the choice to the read and back to nothing in `journey.rs`, and a folder replaced by a link after it was chosen is refused. Choosing with the panel of the system was not tried with a pointer; the steps are in [checks.md](checks.md).
- Where it differs from what follows: a folder name is a lowercase letter and then lowercase letters, digits and hyphens, 32 at most; the folder kept is where the path picked leads, links followed, not the path as picked; the home folder itself is refused; and `grants.folders` is a list of `{ "name", "path" }`, since the file is merged key by key and a key of an object would outlive its revocation. `plugins/manifest` and `plugins/outdated` keep their fixed files and their link, since a folder would grant more than they read.
- Before it, a manifest named fixed paths, and a plugin that should look at a folder of the user's choice asked for one fixed path where the user put a link.
- The manifest gains, next to `paths`, an optional `folders`: a list of names the plugin gives the folders it needs, such as `{ "folders": [{ "name": "repository", "title": "Repository" }] }`. An older Blossom ignores the key, so the manifest keeps its version, and the plugin still works through its fixed paths.
- The Plugins pane shows a button per folder, "Choose…", which opens the panel of the system for one folder under the home folder. The core stores the folder picked under `grants.folders` of the plugin, by its name, as `~/…`, and revoking forgets it.
- The plugin reads and lists inside it by its name: `{ "path": "@repository/.git/HEAD" }`. The host replaces the name with the folder stored, and applies the rules of `read` and `list` to the result, so the plugin never learns where the folder is.
- Done when: a plugin that asks for a folder by name reads nothing until the user picks one, reads inside it once picked, and nothing once revoked; the pane shows the folder picked; the tests of the host cover a name that was not picked, `..` after the name, and a link out of the folder.

### The headers of an answer

- Layers: protocol, plugin SDK, infrastructure.
- Built: `answerHeaders` and `headers` in the protocol, the checks in the host, `network::get_answering` in the SDK, the probe asks for them through the host against a server of the test, and `plugins/releases` reads its budget. Before it, an answer of `fetch` was a status and a body, so a plugin could not read what a service says in its headers, such as how many requests it has left: `plugins/releases` stops at the first 403 or 429 of GitHub instead of reading `x-ratelimit-remaining`. The host also caps a name at 64 characters, which the specification left open.
- The request gains an optional `answerHeaders`: the names, lowercase, of the headers the plugin wants back, 16 at most, `{ "url": "…", "answerHeaders": ["x-ratelimit-remaining"] }`. The answer gains `headers`, those of them the server sent, each value one line of 256 characters at most, and never `set-cookie`, which a plugin has no use for and which can carry what identifies the user. An older Blossom ignores the key and answers without `headers`, so the version stays; `NetworkResponse` of the SDK gains the field, empty when it is missing.
- A request that asks for `set-cookie`, for more than 16 names or for a name that is not lowercase letters, digits and hyphens is refused as `not_allowed`, so a plugin learns its mistake. A value past 256 characters, or with a character that is not visible ASCII or a space, is left out of `headers`, never cut. A header the server sends several times keeps its first value. The SDK gains `network::get_answering(url, headers, names)`; `network::get` stays as it is.
- Done when: `plugins/releases` reads how many requests it has left and stops before GitHub limits it; the tests of the host cover a header not asked for, `set-cookie` asked for, a value too long, and more than 16 names.

### Settings of a plugin

- Layers: protocol, application, infrastructure, bridge, presentation, plugin SDK, harness.
- Built: `settings` in the manifest, the intent `changeSetting` with the rule in the core, the values under `settings` of the plugin in the configuration file, the host function `settings` and `settings::values` in the SDK, a field per setting in the Plugins pane, and `plugins/releases` reads its repositories from one. See [../decisions/settings.md](../decisions/settings.md). The tests cover a manifest that breaks each limit, a value with a line break, a control, a reordering character, a separator of lines or past 256 characters, a key not declared, the default for an empty value, a module that stops declaring a key, the values through the host with the probe, and hostile repositories in releases that never reach a host but GitHub. The field was not tried with a pointer or VoiceOver; the steps are in [checks.md](checks.md).
- Not built: a choice among declared options, which no plugin needs yet; `plugins/news` and `plugins/outdated` take no setting, since what they read is fixed by what they are.

### Sending to a host

- Layers: protocol, application, infrastructure, bridge, presentation, plugin SDK, harness.
- Built: `sends` in the manifest, granted with the network, `post` in a request of `fetch` with `application/json` and 64 KiB at most, `network::post` in the SDK, "Sends data to <host>" in the Plugins pane, and `Recorded::sent` in the harness. The probe sends a GraphQL query through the real host to a server of the tests, which receives it only once the host it sends to is granted; a type other than JSON, a `content-type` set by the plugin and a body past the limit are refused. See [../decisions/sending.md](../decisions/sending.md).

### More blocks

- Layers: protocol, application, infrastructure, bridge, presentation, theme, plugin SDK, harness.
- Built: a state on a row from the five of a stage, the block `meters` with a progress of two whole numbers, and the block `links`, which opens only a page of a host the plugin was granted. The views they serve, the candidates discarded and what is specified and not built are in [blocks.md](blocks.md); the decision is [../decisions/blocks.md](../decisions/blocks.md). `plugins/status` gives each service a state and a link to its page, `plugins/usage` draws the share of each project as a meter, `plugins/releases` links each release, and the template shows a state. The tests refuse every value at and past each limit, a state outside the five, an address of every bad form and a host not granted; the battery tries every plugin with numbers at and past their limits in its files and its answers; the app has tests that no state is "needs you", no control is light, a row says its state, a meter its percent and a link opens only through the pause. Rendered off screen; not tried with a pointer, the keyboard or VoiceOver, the steps are in [checks.md](checks.md).

### Credentials a plugin never sees

- Layers: protocol, application, infrastructure, bridge, presentation, platform, plugin SDK, harness.
- Built: a token the user types in settings, kept in the Keychain and added by Blossom to the requests of one plugin to one host, which the plugin never reads, with sending it in a `POST` as a grant of its own; and `plugins/linear`, the first plugin with a token, then `plugins/reviews`, the pull requests of GitHub waiting for your review and yours with their checks, in one GraphQL query with a bearer token; its fixtures are written by hand from the documentation of GitHub. See [credentials.md](credentials.md) and [../decisions/credentials.md](../decisions/credentials.md). The Keychain itself was never written by a test: the tests of Rust keep tokens in memory, those of Swift in a double, and the steps with a real key are in the README of `plugins/linear` and in [checks.md](checks.md).
- `plugins/vercel`: the latest deployments of Vercel of the user, with their project, branch, commit, state and age, read with a token of the kind `bearer` for `api.vercel.com`, with a link to the page of each on `vercel.com`, a host it declares a token for that the user leaves empty, since a plugin with a token may ask for no host without one; one `GET` a look, and a team and a count in its settings. Built against the public documentation of the REST API, tested with answers written by hand in that shape, never with a real token; see its README and [checks.md](checks.md).

### Plugins in TypeScript

- Layers: plugin SDK, harness.
- Studied: what a plugin written in TypeScript needs from the host, measured for JavaScript run by an interpreter, for AssemblyScript and for other compilers, with the relaxations the first would need. See [typescript.md](typescript.md).
- Built: `sdks/assemblyscript`, its template for `bun run plugin <name> assemblyscript`, `plugins/status` and `plugins/manifest` written again in it and compared with their Rust through the host, and the harness loading a module built by Bun and running the battery as the binary `conform`. Not tried by hand.

## Open questions

| Question | Why it matters |
|---|---|
| Which plugin does Blossom ship as the example? A token usage indicator is the obvious one. | The sample proves the contract. Built provisionally as a count, `plugins/tally`: usage is read from the files of the user's agents. |
| May a plugin's indicator carry a state color? | Today only sessions do. Built without one, provisionally. |
