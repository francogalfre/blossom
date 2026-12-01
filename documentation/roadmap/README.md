# Roadmap

What exists, what comes next, and what only the owner can decide. The end state is in [../product/vision.md](../product/vision.md).

## State today

A walking skeleton. Every layer is connected, end to end, with the least code that proves it.

| Area | Works | Missing |
|---|---|---|
| Domain | Agent identity with its logo, a name from the catalog or path data that passed the check, session (working, waiting, completed or failed), request (permission with the options offered, and question), priority | Pipelines |
| Application | Notch state, reducer, ear, mode and pending request projections, ports, the running notch, answering a permission request with the selected option or with `cancelled`, removing a closed session at once, the preferences of settings with their defaults, changed through an intent and saved, the mode of the notch with its queue of toasts and its open panel, the plugins of the folder with which ones are on, added and removed through intents, the rule for when a plugin is asked for its indicator, a command or its panel, and what each plugin was granted | The mode `command`; what live, peek and detail show |
| Protocol | `initialize`, `session/started`, `session/update`, `session/closed`, `session/request_permission`, `$/cancel_request`, an optional logo in the manifest of an agent and of a plugin, the contract of a plugin with its contributions and the blocks of a panel, JSON Schema of both | Questions, error responses |
| Infrastructure | Adapter host over stdio, configuration file that keeps the preferences and is written when one changes, a plugin host that lists its folder, inspects each module before the runtime compiles it, describes it inside limits on time, work, memory and size, installs a file after checking it and removes one, asks each plugin on a thread of its own, cutting off one that is slow, and links the network and files only as granted; the settings and the grants of the plugins in the configuration file | Restarting adapters, reporting failures, resolving `PATH` |
| Bridge | Start, subscribe, send, report a signal; a snapshot of the mode, the ear, the latest cue, the preferences and the plugins, with the logo of each tile; the intents that turn a plugin on and off, add one, remove one, run a command and open or close its panel, grant and revoke a capability, with its indicator, its permissions and the open plugin panel in the snapshot; bindings and xcframework | More FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click, the toast with its sound and trackpad tap, hiding until something needs you and behind a full screen app, all with the values and the motion of the approved design; the settings window in its light and dark colors, following the system or the scheme of the preferences, opened with `⌘,`, with the General, Shortcuts and About panes, whose controls change their preference through the core | Logos, live, peek, detail, the context menu, the Agents pane of settings, first launch |
| SDKs | TypeScript adapter SDK, Rust plugin SDK with the three contributions, and a sample plugin, `plugins/tally` | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, the first with a logo from the catalog, the second with its own and the rest with none, that continues its script when its permission request is answered, and raises a second request from three agents on; with five, a session waits for the user, a request is withdrawn and a session is closed. Claude Code, from its hooks, under the `claude` logo of the catalog: its sessions and their status, and its permission requests, answered from Blossom. Installing the hooks is documented in `adapters/claude/README.md` | Any other agent |
| Tooling | Format, lint, unused-code checks, naming check, hooks, CI | Release pipeline |

The core handles the intents `DismissFinishedSessions`, `ResolveRequest` and `ChangePreference`, and the ones that move the notch between modes: the pointer that engaged, rested or moved away, the next request, later, and opening a session. The app sends `ResolveRequest`, the next request and later from the request panel, the engaged pointer from the notch window, and `ChangePreference` from the settings window. The app reports two signals: a toast that was held for its time, and a full screen app that comes to the front or leaves it. Nothing sends `DismissFinishedSessions` or the resting pointer yet.

## Phases

In order. A phase is ready when its file says what done means. A phase marked blocked needs the owner first.

| Phase | Goal | State | Specification |
|---|---|---|---|
| 1. Idle | Finish what idle mode shows | done | [idle.md](idle.md) |
| 2. Requests | Answer a permission request from Blossom | done | [requests.md](requests.md) |
| 3. First real adapter | Connect Claude Code | built; the checks that need an interactive session are left to the owner | [adapter.md](adapter.md) |
| 4. Visual design | Apply the approved design through the theme | built; the checks left for the owner, by hand, are in the specification | [design.md](design.md) |
| 5. Settings and first launch | Configure adapters without editing JSON | in progress: the preferences are in the core, the window opens and the General pane works; Shortcuts and About are built too; Agents and first launch are left | [settings.md](settings.md) |
| 6. Remaining modes | `hidden`, `live`, `toast`, peek, detail and the context menu | in progress: the core decides the mode, and the toast and hidden are built; peek, the context menu, live and detail are next | [modes.md](modes.md) |
| 7. Command bar | Act on agents from the keyboard | ready, after phase 6 | [command.md](command.md) |
| 8. Pipelines | Show CI/CD runs and stages | ready, after phases 6 and 12 | [pipelines.md](pipelines.md) |
| 9. Plugins | Indicators, commands and panels from WASM plugins | in progress: the contract, the SDK, a sample plugin, and everything that needs no interface is built: finding, adding and removing plugins, asking them, and their permissions; and the interface waits for phases 5, 6 and 7 | [plugins.md](plugins.md) |
| 10. Distribution | Ad hoc signed builds, Sparkle feed, a Homebrew tap | ready; updates after phase 5 | [distribution.md](distribution.md) |
| 11. Windows and Linux | Native apps on the same core | later | none yet |
| 12. Logos | Agents and plugins show their own logo | in progress: the manifests of an agent and of a plugin carry a logo, and the logo of an agent reaches the tile record; the catalog and the tile that draws a logo each have a pull request | [logos.md](logos.md) |

Phases 3 and 4 can run in parallel: one works in the core and the adapters, the other in the theme. Phase 12 edits the same manifest as phase 3, so it follows it.

The teaser shows views that no phase covers. [concepts.md](concepts.md) lists them and says where each would belong.

## Picking a task

1. Take the first unclaimed task of the earliest ready phase.
2. Check the open pull requests: an open pull request that names the task is a claim.
3. Open a draft pull request named after the task before writing code.
4. Follow [../contributing.md](../contributing.md).

If a task turns out to need a product decision, stop, write the question under "Open questions" below in your pull request, and pick another task. Do not decide for the owner.

## Writing a phase specification

When the owner specifies a blocked phase, add a file here named after it, one lowercase word, with the same sections as [idle.md](idle.md): goal, scope, out of scope, tasks with acceptance criteria, and the layers each task touches. Link it from the table above.

## Open questions

Only the owner answers these. Each one blocks the work named next to it.

| Question | Blocks |
|---|---|
| May Blossom ship the logos of the other products without a source? Codex is decided: yes. | Those products showing a logo instead of initials |
| How does a question request travel in the protocol, and what can the user answer? | Questions |
| Which two colors does the tile of a plugin take? The logo of a plugin goes in a tile, the colors of a tile come from the manifest, and the manifest of a plugin has a name, a logo and its contributions, and no colors. | Nothing yet; the first surface that names a plugin, in phase 9 |
| Should a `claude -p` run, which opens and closes within seconds, appear in the notch? | Nothing; phase 3 shows them |
| What does a session show before its first prompt, and after `/clear` or a resume? Today it counts as working, with no badge. | Nothing today; live mode in phase 6 |
| Should the request panel show the rule that Always adds, and the content of a file a tool writes? Today it shows the command or the path, and Always is offered only for a rule with content. | Nothing; what the user sees before answering a Claude Code request |
| How long may the description of a request grow before it scrolls, and what signals that there is more? | Nothing; the request panel |
| Should Blossom sit above other notch apps? Today it is one level above the menu bar. | Nothing; visible when another notch app runs |
| How are adapter commands resolved for an app launched from Finder? | Phase 5 |
| Does `⌘Q` quit while the context menu of the ear is open? The design draws the key next to "Quit Blossom" in that menu, which opens on the notch, and the owner decided that `⌘Q` does not quit while the notch has the keyboard, see [../decisions/quit.md](../decisions/quit.md). | The key in the context menu, in phase 6; the item itself is not blocked |
| May Blossom use a private call of the window server, `CGSSetGlobalHotKeyOperatingMode`, to turn the system's shortcuts off while a shortcut is recorded? The public call needs the Accessibility permission; the private one may not, and can break with any release of macOS. See [../decisions/recording.md](../decisions/recording.md). | Nothing; refusing a system shortcut with a reason, in the Shortcuts pane |
| Which panel of first launch offers opening at login, and with which control? The owner decided that it is offered there; the design of the three panels does not show it. | The offer, with first launch in phase 5 |
| What do "the licenses" in the About pane link to? Today the link opens the `LICENSE` file of the repository; a page with the licenses of what Blossom ships does not exist. | Nothing; the About pane |

## Decided while the owner was away

The owner delegated these while phase 6 was built. Each one is the most conservative option and easy to undo. They are his to confirm or change; until then they are what the app does.

| Decided | Discarded | To revert |
|---|---|---|
| While GitHub Actions does not start, a pull request is merged on the same pipeline run locally: main merged in, `bun run generate`, then format, lint, build and test with the turbo cache off, a fresh reviewer, and a "Verified locally" section in the pull request. Main is checked whole in a clean worktree from time to time. | Waiting for Actions, which stopped starting jobs on 1 December because of the billing of the account. | Fix the billing or the spending limit, then run the workflow on main once; from then on wait for it again. |
| The toast for "needs you" is raised by a session that waits without a request, and it leaves after its time like the others. A request never raises one: its panel opens by itself. | A toast for a request that arrives while another panel is open. | In the reducer, queue a toast in the `RequestRaised` arm when the panel does not open. |
| A toast says "<agent> is done", "<agent> failed" or "<agent> needs you", and then "It is your turn", "It stopped on an error" or "It is waiting for you". | Only a title, until sessions have one of their own. | The strings of `ToastMessageView` and the String Catalog. |
| The sounds are the system's Tink, Basso and Pop, for needs you, failed and done. | Sound files of Blossom's own, which do not exist. | `ThemeSounds`. |
| A request plays the cue of "needs you" when it arrives, although it raises no toast. What raises no toast plays nothing. | Sound only with a toast, which would leave a request silent. | The end of `reduce` in `crates/application/src/reducer.rs`. |
| A toast that says done is not shown again once a panel interrupts it. One for a failure or a session that waits is held again when the panel closes. | Holding every interrupted toast again, or none. | The start of `reduce` in `crates/application/src/reducer.rs`. |
| A toast takes neither the mouse nor the keys: the window has no interactive region while one is shown. | A toast that the pointer can enter, which would swallow clicks meant for the app below. | `interactiveRegion` in `ShellView`. |
| A cue plays when it is raised, also for a toast that waits behind a panel, with one tap for every kind. | Playing it when the toast is shown; a tap per kind. | The end of `reduce`; `FeedbackPlayer`. |
| A toast waits while a panel is open and is shown when it closes. | A toast that takes the place of an open panel. | The order in `Mode::from` in `crates/application/src/mode/mod.rs`. |
| A toast that stopped being true before its turn is dropped, and so is one that waited when the notch became concealed. | Showing it late, or once the notch is back. | `settle` and `is_still_true` in `crates/application/src/reducer.rs`. |
| Exactly one working session is live whatever the others are, and a session with a pending request does not count as working. | Live only while nothing else is in the ear. | `LiveSession::promoted` in `crates/application/src/mode/live.rs`. |
| With a request pending, the pointer on the ear opens the request panel and peek does not open. | Peek opening there, with the request one click away. | The check on the shown request in the `RestPointer` arm of the reducer. |
| A request that arrives while peek or detail is open leaves it open; its panel opens when that one closes. | The request panel taking the place of peek under the pointer. | The `RequestRaised` and `MovePointerAway` arms of the reducer. |
| Opening the row of a session with a pending request shows that request, not its detail. | Detail first, with the request reached from there. | The `OpenSession` arm of the reducer. |
| Detail closes once the pointer is away, like peek. | A detail panel that stays until a key closes it. | The `MovePointerAway` arm of the reducer. |
| Hidden draws nothing at all, so on a screen without a notch the virtual notch goes too. | Keeping the virtual notch, which would sit as a black shape over a full screen video. | The opacity of the shape in `ShellView`. |
| The interactive region exists whenever the ear is drawn, but not under a toast, so the pointer is watched as long as a session exists. | A region only while a request is pending, with the app deciding what the pointer may open. | `interactiveRegion` in `ShellView`; see [../decisions/keys.md](../decisions/keys.md). |
| When a release build starts and the login items disagree with the switch "Open Blossom at login", the switch wins: Blossom adds itself or takes itself out. The owner said to reconcile, and only in release builds, which reads as Blossom changing the login items; he did not say which side wins. This is that reading and not the most cautious option: a user who takes Blossom out in System Settings and leaves the switch on gets it back. | The switch following the system, so that taking Blossom out in System Settings also turns the switch off and Blossom never changes the login items by starting. | `mustTellTheSystem` in `apps/macos/sources/platform/login/item.swift`; see [../decisions/login.md](../decisions/login.md). |
| The hooks of the Claude Code adapter ignore the user's curl configuration: every command starts with `/usr/bin/curl -q`. | Honouring `~/.curlrc` and its siblings, a proxy included. | Drop the flag from the commands of `adapters/claude/settings.json`, which reopens the hole: a line of such a file can make a hook print a decision. |
| Always is offered only when every rule Claude Code suggests names one tool and has content beyond wildcards. | Offering it for a rule that allows a whole tool. | Accept a rule without content in `adapters/claude/source/hook/rule.ts`. |
| The title of a Claude Code request shows control and reordering characters as their escapes, and the other fields of a shell command before it. | Showing the text as Claude Code sent it. | `adapters/claude/source/hook/title.ts`. |
| A full screen app in front means the active app presents itself in native full screen. An app that only hides the menu bar does not count. | Counting every app that hides the menu bar. | `Frontmost` in the platform layer. |
| Hiding in full screen follows the active app, not the display of the notch: with two displays it can hide for a full screen app on the other one, and stay for one on its own display while another app is active. | Looking at the Space of the notch's own display, which the system does not publish. | `Frontmost` in the platform layer. |
| The menu bar that the pointer brings down in full screen does not bring the notch back. | Showing the notch with the menu bar. | `Frontmost` in the platform layer. |
| `⌘Q` quits Blossom while the settings window is open and the notch does not have the keyboard. The owner decided that it does not quit while the notch has it, and that quitting is explicit; a `⌘Q` pressed in Blossom's own window is taken as explicit. This is not the most cautious option: it is what a Mac app does in its own window. | A "Quit Blossom" item without a key, reached only with a click, which is the most cautious. | The key equivalent of the item in `apps/macos/sources/platform/menu/application.swift`; see [../decisions/quit.md](../decisions/quit.md). |
| The system's shortcuts are not turned off while a shortcut is recorded. The owner asked for it unless the only way needs a permission that raises a dialog. The public call needs the Accessibility permission by its header and by a reading of its code; that was taken as true without running it. A private call of the window server may work without the permission, and it was left out. | Calling the public one anyway; asking for the permission; the private call, which is an open question above. | Build it as [../decisions/recording.md](../decisions/recording.md) describes, in `apps/macos/sources/platform/shortcut/recorder.swift`. |
| The contract of a plugin is four exports with fixed names, `describe`, `indicator`, `command` and `panel`, and one integer version in the manifest. A plugin of another version is not loaded. See [../decisions/contract.md](../decisions/contract.md). | Exports named by the manifest; one export with a discriminator. | `crates/protocol/src/plugin` and the export names in `sdks/plugin` and the plugin host. |
| The panel of a plugin is a title, one secondary line and blocks of four kinds: rows, chips, a code block and buttons. A block of another kind makes the answer unreadable. | Reading an unknown block as empty; a header that is one more block. | `Block` in `crates/protocol/src/plugin/block.rs`. |
| A button in the panel of a plugin runs a command of that plugin and nothing else. | A button that opens a link. | `Button` in `crates/protocol/src/plugin/button.rs`. |
| The indicator of a plugin and the chips of its panel are neutral: no state color. It answers the second question of [plugins.md](plugins.md) with no, until the owner says otherwise. | A state on the indicator. | Add the field to `Indicator` in `crates/protocol/src/plugin/indicator.rs`; an addition, no new version. |
| Every text a plugin sends is one plain line within a limit: 128 characters, 32 for the indicator, 8192 for a code block, 32 items in a list. It holds no control, reordering or invisible character, read from the Unicode category of each, and no more than four stacked marks. A manifest that breaks a limit is refused with the reason. | Cutting the text to fit; letting any character through. | `crates/protocol/src/plugin/limits.rs` and `crates/infrastructure/src/plugin/translation.rs`. |
| The host names a plugin after its file; the manifest carries no identifier. A command identifier is lowercase letters, digits, dots, underscores and hyphens, 64 at most. | An identifier in the manifest; any text as a command identifier. | `crates/protocol/src/plugin/command.rs` and `is_command_identifier` in `crates/infrastructure/src/plugin/text.rs`. |
| The sample plugin is a count, `plugins/tally`, not the usage indicator of the specification: usage is read from the files of the user's agents, and a sample must not read them. It answers the first question of [plugins.md](plugins.md). | A usage indicator with invented numbers. | Replace `plugins/tally`; the tests of the plugin host name it. |
| Plugins live in the folder `plugins` next to the configuration file, one file each, named `<identifier>.wasm` with lowercase words and hyphens. Other files and links are not plugins. See [../decisions/installation.md](../decisions/installation.md). | A folder per plugin; a folder the user chooses. | `PLUGIN_FOLDER` in `crates/bridge/src/core.rs` and `crates/infrastructure/src/plugin/folder.rs`. |
| A plugin found in the folder is off until the user turns it on. One the user adds through Blossom starts on. | Turning on whatever is in the folder. | `record` in `crates/application/src/plugin/registry.rs`. |
| Every module in the folder is described at start, also one that is off: its `describe` runs in the sandbox with no host function. | Storing the name in the configuration file and running nothing of a plugin that is off. | `discover` in `crates/infrastructure/src/plugin/loader.rs`. |
| A call to a plugin gets 2 seconds, 2 000 000 000 units of fuel and 16 MiB of memory; a module is 32 MiB at most and a manifest 64 KiB. Past any of them the plugin failed. | Longer or no limits. | `TIME_LIMIT` in `crates/application/src/plugin/limit.rs` and the constants of `crates/infrastructure/src/plugin/sandbox.rs` and `module.rs`. |
| A module is inspected before it is compiled and refused if it has a start function, a table without a small maximum, a feature past the second version of WebAssembly, functions or blocks that return several values, or functions too large or too costly to compile: 64 KiB, 512 locals, 32 parameters and 256 nested blocks each, 64 MiB of size times variables, the values on the stack among them, plus the cube of the nesting, the square of the branches, and 200 a branch and 40 a call or a reference to a function in all; no instruction on a table; compiled one function at a time. | Trusting the limits of the runtime, which start after compiling. | The constants of `crates/infrastructure/src/plugin/inspection.rs`. |
| The folder gives 64 plugins at most, and one thread describes and adds them one at a time, with 30 seconds for each. | A thread per module. | `MAXIMUM_PLUGIN_COUNT` in `folder.rs` and `DEADLINE` in `loader.rs`. |
| Adding a file checks it first and copies it only if it describes itself; adding over a plugin replaces it and starts its settings again; removing deletes the module. | Keeping a file that failed; keeping the settings of the replaced plugin. | `install` in `crates/infrastructure/src/plugin/loader.rs` and `record` in the registry. |
| The folder is read once, at start, and never watched. | Watching the folder. | `start` in `crates/infrastructure/src/plugin/loader.rs`. |
| Why a plugin failed is one of seven kinds that the app words, four of them with a detail in English for its author. | A sentence written by the core. | `PluginFailure` in `crates/application/src/plugin/failure.rs`. |
| The indicator of a plugin is asked when peek opens and stays fresh until the app reports that the interval of its theme passed, with the round the snapshot carried. The core reads no clock. See [../decisions/asking.md](../decisions/asking.md). | A timer in the core; asking every time peek opens. | `ask_for_stale_indicators` and `age_indicators` in `crates/application/src/plugin/registry.rs`. |
| A plugin that is cut off or answers wrong is unavailable until its next answer, and loses what it remembered: the host loads its module again. | Unavailable until the user turns it off and on; keeping the module after a failed call. | `fail` in the registry and `serve` in `crates/infrastructure/src/plugin/worker.rs`. |
| A command that answers with nothing while the panel of its plugin is open makes the host ask for the panel again. Running a command makes the indicator of its plugin stale. | A panel that stays as it was until the plugin returns it. | `caused_by` in `crates/application/src/plugin/task.rs` and `keep` in the registry. |
| One plugin panel is open at a time, opened and closed by intents and kept in the registry, not in the mode of the notch. | A fourth form of the panel of the notch, decided before it can be drawn. | `panel` of `PluginRegistry`; the interface makes it a `PanelForm`. |
| Each plugin that is asked has one thread, and eight questions may wait for it; one more fails at once. | One thread for every plugin; a line without end. | `WAITING_QUESTIONS` in `crates/infrastructure/src/plugin/worker.rs`. |
| A plugin may be granted two capabilities, the network and files, each with the scope its manifest asks for. The clipboard is not built. See [../decisions/permissions.md](../decisions/permissions.md). | The clipboard, which needs the platform layer; writing files. | `crates/infrastructure/src/plugin/linking.rs`. |
| A grant stores the hosts or the paths asked for at that moment, and a plugin has what it asks for and was granted, both. | One switch that allows whatever the manifest asks, also later. | `access` in `crates/application/src/plugin/registry.rs`. |
| The network is `GET` over `https` on port 443 to a granted host by its exact name, with no redirect followed, no proxy, no header that changes the host or the framing, and only public addresses; exactly `localhost` and `127.0.0.1` may use `http` when granted. | Wildcards, other methods, following redirects, the proxy of the environment, private addresses. | `crates/infrastructure/src/plugin/network.rs`. |
| Files are read only, as text of 1 MiB at most, under the home folder, with links followed before the check; a missing file is refused like one outside the grant. A grant or a revocation raises the generation of the plugin. | Writing; paths outside the home folder; WASI. | `crates/infrastructure/src/plugin/files.rs`. |
| A capability that was not granted is linked to a function that only refuses, and a change of grant links the module again on the next call. | One function that is always linked and checks inside. | `functions` in `crates/infrastructure/src/plugin/linking.rs` and `answer` in `worker.rs`. |
| An answer counts only for the generation of the plugin it was asked in, raised when the plugin is found, described, added, turned on or off; a thread of an older generation stops before its next question. A late answer of a command opens its panel only if nothing was opened or closed since. Peek that opens without the user asks no plugin. | Keeping the thread of a plugin that was turned off until its line is empty; applying every answer that arrives. | `generation` in `crates/application/src/plugin/registry.rs` and `crates/infrastructure/src/plugin/worker.rs`, `command_panel` in the registry, `is_the_user` in `crates/application/src/reducer.rs`. |

## Known gaps

Not phases, but things a task nearby should fix or at least not make worse.

- GitHub Actions does not start jobs: the account reports failed payments or a spending limit. The repository is private and its workflow runs on macOS. Nothing merged since then has run in CI.
- The app reads the newest snapshot only, and a snapshot carries the latest cue. Two cues raised before the app reads one play as the later one, so a failure followed at once by a completion can play no sound.
- The row in settings says "Trackpad tap when a panel opens or you approve". The tap goes with a request that arrives and also with a toast, and the tap on approving a request is not built.

- An adapter that fails to start aborts the launch of the whole core, and the app shows an error and quits.
- An adapter that speaks another protocol version or sends an invalid manifest is dropped silently. The user is never told.
- An adapter that exits is not restarted, and its sessions stay in the notch. Its pending requests do not: the host withdraws them.
- Writes to an adapter block. An adapter that stops reading its standard input can hang the thread that answers it, including the one that sends intents.
- Agent and session identifiers are not namespaced by adapter. Two adapters can collide. Request identifiers cannot: the host mints them.
- The translation from wire messages to events has tests of its own only for the logo of an agent. For the rest, only the smoke tests of the adapter host pass through it.
- The host reads a line of any length from an adapter before it looks at it. A line of tens of megabytes can cost it gigabytes of memory for a moment, depending on what the line holds.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
- While the settings window has the keyboard, a pointer that armed a request panel and left does not give the keyboard back to the settings window: it takes a click. [../decisions/keys.md](../decisions/keys.md) only covers an app that is not active.
- While a shortcut is being recorded the system's own shortcuts still work, so pressing one the system acts on first triggers it and shows no reason. See [../decisions/recording.md](../decisions/recording.md).
- The command shortcut is recorded and stored, and nothing registers it with the system yet: that arrives with the command bar in phase 7. Until then only the system's own shortcuts refuse a recording; one that another app holds, or that Blossom's own menu uses, such as `⌘,`, is accepted.
- When the system refuses to add or remove Blossom as a login item, the switch still shows what the user chose, and the user is not told.
- A preference that cannot be written to the configuration file holds until the app quits, and the user is not told. The same goes for the settings of a plugin, and for a removed plugin whose module could not be deleted: it comes back at the next start, off.
- A plugin that was granted files and the network can send what it reads to the host it was granted. The Plugins pane has to show the paths and the hosts next to each switch.
- Nothing reports that the indicators of the plugins aged yet: the app sends that signal once the strip of indicators is drawn. Until then an indicator is asked once and again only after a command of its plugin.
- The check on the text of a plugin reads the Unicode category of each character, but a line of plain text can still be wider than its place, and a few letters that draw as nothing are listed by hand: `U+16FE4` and `U+1D159` still pass. Two joiners in a row may follow any visible character, a letter too, which hides a few bits in a name; allowing them only after emoji and the scripts that need them would close it. Subdivision flags and emoji in their text style are refused. Whatever draws the text of a plugin should clip it to its line.
- A module is compiled inside Blossom, and compiling cannot be interrupted. The inspection keeps it short, and one module is compiled at a time, but a module built on purpose to pass the inspection and compile slowly still costs its time at every start: in the security review, 10 to 15 seconds of one core and about half a gigabyte each, and up to 64 of them fit in the folder. Describing in a child process that can be killed would close it; [../decisions/threads.md](../decisions/threads.md) already says to look again when the core needs to cancel work.
- A file the user picks is checked to be a regular file and then opened. If another process of the user swaps it for a named pipe in between, opening waits for a writer and no later file is added until Blossom starts again. Opening without waiting and checking the opened file would close it.
- A module that sets its own error to the words the runtime uses for running out of time is reported as exhausted. Every kind is a failure, so nothing follows from it today.
- The core writes the configuration file through `configuration.temporary` with a call that follows a link left at that name. The plugin folder does not; the store of the configuration should do the same.
- Describing a plugin compiles its module again at every start, and so does the first question to it. Nothing is cached, on purpose, see [../decisions/installation.md](../decisions/installation.md); with many large plugins the list takes a moment to fill.
- A Claude Code that is killed or crashes sends no `SessionEnd`, so its session stays in the notch until Blossom restarts.
- The socket of the Claude Code adapter is closed to the other users of the Mac, not to the user's own processes. A process that runs as the user can post events to it, which can show a false request or withdraw a real one, and one that listens on the socket while Blossom is not running receives every hook payload and can answer a permission request with allow. Such a process can also rewrite the user's Claude Code settings; see [../decisions/socket.md](../decisions/socket.md).
