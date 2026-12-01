# Roadmap

What exists, what comes next, and what only the owner can decide. The end state is in [../product/vision.md](../product/vision.md).

## State today

A walking skeleton. Every layer is connected, end to end, with the least code that proves it.

| Area | Works | Missing |
|---|---|---|
| Domain | Agent identity with its logo, a name from the catalog or path data that passed the check, session (working, waiting, completed or failed), request (permission with the options offered, and question), priority | Pipelines |
| Application | Notch state, reducer, ear, mode and pending request projections, ports, the running notch, answering a permission request with the selected option or with `cancelled`, removing a closed session at once, the preferences of settings with their defaults, changed through an intent and saved, the adapters with their status and the reason one stopped, turned on and off, added and removed through intents and saved, the mode of the notch with its queue of toasts and its open panel | The mode `command`; what live, peek and detail show |
| Protocol | `initialize`, `session/started`, `session/update`, `session/closed`, `session/request_permission`, `$/cancel_request`, an optional logo in the manifest of an agent and of a plugin, JSON Schema | Questions, error responses |
| Infrastructure | Adapter host over stdio, configuration file that keeps the preferences and is written when one changes, plugin loading that returns the name and the logo of a plugin, starting an adapter with the inherited path and a fixed list of folders, stopping one, reporting why one stopped, writing the list of adapters into the configuration | A limit of time for `initialize`; ending what an adapter started itself |
| Bridge | Start, subscribe, send, report a signal; a snapshot of the mode, the ear, the latest cue, the preferences and the adapters, with the logo of each tile; bindings and xcframework | More FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click, the toast with its sound and trackpad tap, hiding until something needs you and behind a full screen app, all with the values and the motion of the approved design; the settings window in its light and dark colors, following the system or the scheme of the preferences, opened with `⌘,`, with the General, Shortcuts and About panes, whose controls change their preference through the core, and the Agents pane, which lists the adapters, turns them on and off, adds and removes one and says why one stopped | Logos, live, peek, detail, the context menu, first launch |
| SDKs | TypeScript adapter SDK, Rust plugin SDK | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, the first with a logo from the catalog, the second with its own and the rest with none, that continues its script when its permission request is answered, and raises a second request from three agents on; with five, a session waits for the user, a request is withdrawn and a session is closed. Claude Code, from its hooks, under the `claude` logo of the catalog: its sessions and their status, and its permission requests, answered from Blossom. Installing the hooks is documented in `adapters/claude/README.md` | Any other agent |
| Tooling | Format, lint, unused-code checks, naming check, hooks, CI | Release pipeline |

The core handles the intents `DismissFinishedSessions`, `ResolveRequest` and `ChangePreference`, and the ones that move the notch between modes: the pointer that engaged, rested or moved away, the next request, later, and opening a session; and the ones of the adapters: turning one on or off, adding, removing and starting one again, which the Agents pane of settings sends. The app sends `ResolveRequest`, the next request and later from the request panel, the engaged pointer from the notch window, and `ChangePreference` from the settings window. The app reports two signals: a toast that was held for its time, and a full screen app that comes to the front or leaves it. Nothing sends `DismissFinishedSessions` or the resting pointer yet.

## Phases

In order. A phase is ready when its file says what done means. A phase marked blocked needs the owner first.

| Phase | Goal | State | Specification |
|---|---|---|---|
| 1. Idle | Finish what idle mode shows | done | [idle.md](idle.md) |
| 2. Requests | Answer a permission request from Blossom | done | [requests.md](requests.md) |
| 3. First real adapter | Connect Claude Code | built; the checks that need an interactive session are left to the owner | [adapter.md](adapter.md) |
| 4. Visual design | Apply the approved design through the theme | built; the checks left for the owner, by hand, are in the specification | [design.md](design.md) |
| 5. Settings and first launch | Configure adapters without editing JSON | in progress: the preferences are in the core, the window opens and the General pane works; Shortcuts, About and Agents are built too; first launch is left | [settings.md](settings.md) |
| 6. Remaining modes | `hidden`, `live`, `toast`, peek, detail and the context menu | in progress: the core decides the mode, and the toast and hidden are built; peek, the context menu, live and detail are next | [modes.md](modes.md) |
| 7. Command bar | Act on agents from the keyboard | ready, after phase 6 | [command.md](command.md) |
| 8. Pipelines | Show CI/CD runs and stages | ready, after phases 6 and 12 | [pipelines.md](pipelines.md) |
| 9. Plugins | Indicators, commands and panels from WASM plugins | ready, after phases 5, 6 and 7 | [plugins.md](plugins.md) |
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
| Which two colors does the tile of a plugin take? The logo of a plugin goes in a tile, the colors of a tile come from the manifest, and the manifest of a plugin has a name and a logo only. | Nothing yet; the first surface that names a plugin, in phase 9 |
| Should a `claude -p` run, which opens and closes within seconds, appear in the notch? | Nothing; phase 3 shows them |
| What does a session show before its first prompt, and after `/clear` or a resume? Today it counts as working, with no badge. | Nothing today; live mode in phase 6 |
| Should the request panel show the rule that Always adds, and the content of a file a tool writes? Today it shows the command or the path, and Always is offered only for a rule with content. | Nothing; what the user sees before answering a Claude Code request |
| How long may the description of a request grow before it scrolls, and what signals that there is more? | Nothing; the request panel |
| Should Blossom sit above other notch apps? Today it is one level above the menu bar. | Nothing; visible when another notch app runs |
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
| An adapter is started with the inherited `PATH` followed by a fixed list of folders where developer tools are installed, so a command such as `bun` is found when Blossom starts from Finder. | Asking the login shell for its path, which finds everything a terminal finds and runs the user's shell configuration at every start; and absolute paths only. | Remove `SearchPath` in `crates/infrastructure/src/adapter/search.rs` and the line of the adapter host that sets `PATH`. A configuration that names a command without its folder then stops working from Finder. See [../decisions/commands.md](../decisions/commands.md). |
| An adapter that stops by itself keeps its sessions in the notch as they were, which is what happened before. They leave when the user starts it again, turns it off or removes it. | Taking them out at once, which also drops a toast that was waiting; and showing them as failed, which the meaning of the failed color in [../design/tokens.md](../design/tokens.md) hints at. | The `stop` and `restart` functions in `crates/application/src/adapter/changes.rs`; see [../decisions/lifecycle.md](../decisions/lifecycle.md). |
| A stopped adapter is started again only when the user asks, with an intent of its own, or with the next launch of Blossom. | Starting it again by itself; and starting it again only by turning it off and on. | The `RestartAdapter` intent and its arm in the reducer. |
| A session belongs to the adapter that announced it last, which the adapter host reports with an event of its own. | Reading it from the agent of the session. Two adapters can announce the same agent. | `SessionClaimed` in `crates/application/src/event.rs` and `claim` in `crates/application/src/adapter/changes.rs`. |
| Removing an adapter takes the agents that only it announced, and that have no session left, out of the state. Nothing else removes an agent: one that a later manifest no longer names stays. | Keeping every agent ever announced. | `remove` in `crates/application/src/adapter/changes.rs`. |
| An adapter that is off and was not seen running since Blossom started has no name and no tile, so a list shows the name of its program, such as `bun`. | Storing the manifest of each adapter in the configuration. | A field next to `enabled` in `crates/infrastructure/src/storage/document.rs`, read into the adapter at start. |
| An adapter is added by its command as one line, split at white space, with single or double quotes around a word that has spaces and no other escape. `~` is not expanded. A command that is already configured adds nothing. | A field per argument, and the rules of a shell. | `AdapterCommand::parse` in `crates/application/src/configuration/command.rs`. |
| The configuration gains `enabled` per adapter, and the core writes the `adapters` list from its state when the list or a switch changes. An adapter added to the file by hand while Blossom runs is lost at that moment. | Reading the file again before every write and keeping what it does not know of. | `save_adapters` in `crates/infrastructure/src/storage/file.rs`. |
| A row of the Agents pane is an adapter, under the name of its manifest, with the tile of the first agent it announced. The design says a row per agent, with its command and a switch, and an adapter can bring several agents that share one command and one process. | A row per agent, with switches that would turn the same process on and off. | `AdapterSummary` in `crates/application/src/adapter/summary.rs` and the rows of `apps/macos/sources/presentation/settings/agents.swift`. |
| An agent can be removed only while it is off, so removing one that runs takes two steps. The core says so in what it delivers for a list, and the pane draws "Remove" where it does; the intent itself removes an adapter in any state. | A button on every row, and a confirmation. | `can_be_removed` in `crates/application/src/adapter/summary.rs`. |
| "Add agent" opens a row under the list where the command is typed as one line. "Add" and Return send it and close the row, whatever the core does with it. | A sheet or a second window; settings stays the only window. | `AddingAdapterView` in `apps/macos/sources/presentation/settings/agents/adding.swift`. |
| "Edit the configuration file" shows the file in Finder and opens nothing: which app edits a JSON file is the user's choice. When the file does not exist yet it shows the nearest folder that does. | Opening the file with the app the system gives to JSON. | `FileViewer` in `apps/macos/sources/platform/files/viewer.swift`. |
| A change that cannot be written to the configuration file stays in force until Blossom quits. The settings window says "Not saved", and the next change writes again the part that is behind, the preferences or the list of adapters, never the other. | Undoing the change; trying again on a timer; and writing everything again, which would put the list of the state over adapters added to the file by hand after a preference failed. | `save_what_changed` in `crates/application/src/notch.rs`; see [../decisions/preferences.md](../decisions/preferences.md). |
| When the system refuses to add or remove the login item, the switch stays as the user set it and the General pane says that the system did not accept it. A request that fails while the system already has what the switch says is not a refusal. | Turning the switch back, which would also store the refusal as the user's choice. | `follow` in `apps/macos/sources/platform/login/item.swift` and the note of the Notch group in `apps/macos/sources/presentation/settings/general.swift`. |

## Known gaps

Not phases, but things a task nearby should fix or at least not make worse.

- GitHub Actions does not start jobs: the account reports failed payments or a spending limit. The repository is private and its workflow runs on macOS. Nothing merged since then has run in CI.
- The app reads the newest snapshot only, and a snapshot carries the latest cue. Two cues raised before the app reads one play as the later one, so a failure followed at once by a completion can play no sound.
- The row in settings says "Trackpad tap when a panel opens or you approve". The tap goes with a request that arrives and also with a toast, and the tap on approving a request is not built.

- An adapter that stops is not started again by itself, and nothing in the notch says that it stopped: its sessions stay as they were until the user starts it again, turns it off or removes it. The Agents pane of settings says why it stopped.
- A command typed in the Agents pane that is empty or already configured adds nothing: the row closes, the line is gone and the pane does not say why.
- The Agents pane was rendered off screen and its model and the core behind it have tests; nobody has clicked it. What is left to try by hand is in [settings.md](settings.md).
- While the settings window has the keyboard, a pointer that armed a request panel and left did not give the keyboard back to the settings window: it took a click. The panel now gives it back, see [../decisions/keys.md](../decisions/keys.md); the value type that decides has tests and nobody has tried it with a pointer. To try, with `bun run dev` and a request pending: arm the panel, press `⌘,`, open Agents, click "Add agent" and type `abc`; rest the pointer on the request panel for half a second without clicking, move it down onto the settings window without clicking and type `def`. Expect `abcdef` in the field and the request not answered. Then arm the panel again, answer the request with its key, and type when the panel closes: expect the letters in the field. Then click another app, arm the panel and leave: expect to type in that app, with the settings window staying behind.
- An adapter that never answers `initialize` stays starting for good. Nothing measures how long.
- An adapter is ended by closing its standard input and killed two seconds later. One that stopped reading its input can hold that for those two seconds, the known gap about writes below. A process it started itself and that keeps its output open is not killed with it, and while that one lives an adapter whose own process died is not reported stopped. Reasoned, not seen.
- A line of an adapter that is not UTF-8 kills it, and it is reported as having stopped running. Read in the code; no test covers it.
- Writes to an adapter block. An adapter that stops reading its standard input can hang the thread that answers it, including the one that sends intents.
- Agent and session identifiers are not namespaced by adapter. Two adapters can collide. Request identifiers cannot: the host mints them.
- The translation from wire messages to events has tests of its own for the manifest, the logo of an agent, the protocol version and a session that starts. For the rest, only the smoke tests of the adapter host pass through it.
- The host reads a line of any length from an adapter before it looks at it. A line of tens of megabytes can cost it gigabytes of memory for a moment, depending on what the line holds. The plugin host has the same gap for the manifest a plugin returns: nothing limits its size or the memory of the module.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
- While a shortcut is being recorded the system's own shortcuts still work, so pressing one the system acts on first triggers it and shows no reason. See [../decisions/recording.md](../decisions/recording.md).
- The command shortcut is recorded and stored, and nothing registers it with the system yet: that arrives with the command bar in phase 7. Until then only the system's own shortcuts refuse a recording; one that another app holds, or that Blossom's own menu uses, such as `⌘,`, is accepted.
- A change that could not be written is written again only with the next change. Nothing tries again by itself, and quitting before that loses it. "Not saved" also stays when the user undoes that change while the file still cannot be written, although the file and Blossom then agree. The sentence says the file could not be saved to whatever went wrong, a file that is no longer JSON included, which would also keep Blossom from starting.
- A Claude Code that is killed or crashes sends no `SessionEnd`, so its session stays in the notch until Blossom restarts.
- The socket of the Claude Code adapter is closed to the other users of the Mac, not to the user's own processes. A process that runs as the user can post events to it, which can show a false request or withdraw a real one, and one that listens on the socket while Blossom is not running receives every hook payload and can answer a permission request with allow. Such a process can also rewrite the user's Claude Code settings; see [../decisions/socket.md](../decisions/socket.md).
