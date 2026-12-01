# Roadmap

What exists, what comes next, and what only the owner can decide. The end state is in [../product/vision.md](../product/vision.md).

## State today

A walking skeleton. Every layer is connected, end to end, with the least code that proves it.

| Area | Works | Missing |
|---|---|---|
| Domain | Agent identity with its logo, a name from the catalog or path data that passed the check, session (working, waiting, completed or failed), request (permission with the options offered, and question), priority | Pipelines |
| Application | Notch state, reducer, ear, mode and pending request projections, ports, the running notch, answering a permission request with the selected option or with `cancelled`, removing a closed session at once, the preferences of settings with their defaults, changed through an intent and saved, the mode of the notch with its queue of toasts and its open panel | The mode `command` |
| Protocol | `initialize`, `session/started`, `session/update`, `session/closed`, `session/request_permission`, `$/cancel_request`, an optional logo in the manifest of an agent and of a plugin, JSON Schema | Questions, error responses |
| Infrastructure | Adapter host over stdio, configuration file that keeps the preferences and is written when one changes, plugin loading that returns the name and the logo of a plugin | Restarting adapters, reporting failures, resolving `PATH` |
| Bridge | Start, subscribe, send, report a signal; a snapshot of the mode, the ear, the latest cue and the preferences, with the logo of each tile; bindings and xcframework | More FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click, the toast with its sound and trackpad tap, the tap on approving a request, hiding until something needs you and behind a full screen app, peek with its sessions grouped by agent, detail with the header of a session, live with the one working session on both sides of the notch, the context menu of the ear, all with the values and the motion of the approved design; the settings window in its light and dark colors, following the system or the scheme of the preferences, opened with `⌘,`, with the General, Shortcuts and About panes, whose controls change their preference through the core | Logos, the context, steps and output of detail, the Agents pane of settings, first launch |
| SDKs | TypeScript adapter SDK, Rust plugin SDK | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, the first with a logo from the catalog, the second with its own and the rest with none, that continues its script when its permission request is answered, and raises a second request from three agents on; with five, a session waits for the user, a request is withdrawn and a session is closed. Claude Code, from its hooks, under the `claude` logo of the catalog: its sessions and their status, and its permission requests, answered from Blossom. Installing the hooks is documented in `adapters/claude/README.md` | Any other agent |
| Tooling | Format, lint, unused-code checks, naming check, hooks, CI | Release pipeline |

The core handles the intents `DismissFinishedSessions`, `ResolveRequest` and `ChangePreference`, and the ones that move the notch between modes: the pointer that engaged, rested or moved away, the next request, later, and opening a session. The app sends `ResolveRequest`, the next request and later from the request panel, the engaged pointer from the notch window, and `ChangePreference` from the settings window. The app reports two signals: a toast that was held for its time, and a full screen app that comes to the front or leaves it. It sends the resting and the leaving pointer, the row that is opened and the selection from peek. From detail it sends back and the dismissal of one session. The context menu sends `DismissFinishedSessions`, the change of "Hide until something needs you", and its own opening and closing.

## Phases

In order. A phase is ready when its file says what done means. A phase marked blocked needs the owner first.

| Phase | Goal | State | Specification |
|---|---|---|---|
| 1. Idle | Finish what idle mode shows | done | [idle.md](idle.md) |
| 2. Requests | Answer a permission request from Blossom | done | [requests.md](requests.md) |
| 3. First real adapter | Connect Claude Code | built; the checks that need an interactive session are left to the owner | [adapter.md](adapter.md) |
| 4. Visual design | Apply the approved design through the theme | built; the checks left for the owner, by hand, are in the specification | [design.md](design.md) |
| 5. Settings and first launch | Configure adapters without editing JSON | in progress: the preferences are in the core, the window opens and the General pane works; Shortcuts and About are built too; Agents and first launch are left | [settings.md](settings.md) |
| 6. Remaining modes | `hidden`, `live`, `toast`, peek, detail and the context menu | built: the core decides the mode, and the toast, hidden, peek, detail, live and the context menu draw it. What needs a real pointer is left for the owner to check, with a script in each pull request | [modes.md](modes.md) |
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
| Should the request panel show the rule that Always adds, and the content of a file a tool writes? Today it shows the command or the path, and Always is offered only for a rule with content. | Nothing; what the user sees before answering a Claude Code request |
| How long may the description of a request grow before it scrolls, and what signals that there is more? | Nothing; the request panel |
| Should Blossom sit above other notch apps? Today it is one level above the menu bar. | Nothing; visible when another notch app runs |
| How are adapter commands resolved for an app launched from Finder? | Phase 5 |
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
| Approving a request taps for an option that allows, once or always, whether a key or a click chose it; rejecting does not tap. The core raises it as a cue with no sound, also while another cue is held. | A tap for every answer; a tap decided in the app when the button is pressed. | `approves` and the end of `reduce`, `CueKind` and `Cue::sound` in the notch state, `option` and `is_approval` in the domain, the `sound` of the cue in the bridge and `play` in the composition root. |
| Several things in a row play once: a cue is held for two seconds after the app plays it, and meanwhile another is raised only when it has a sound that is on and the held one has none or is less urgent. The app reports the end of the hold as a signal, like the hold of a toast. This is not the least change: it silences what repeats within two seconds. | A cue for every toast and every request, which played three times for three sessions that complete together, and lost the sound of a failure when a completion followed before the app read it. Also discarded: silence for as long as a toast waits or a request panel stays open, which has no limit; an acknowledgement of every cue with a list of the ones not played yet. | `is_heard_over_the_held_cue` and the end of `reduce`, `is_cue_held` in the notch state, the signal `CueElapsed`, `cueHeld` in the model and the task of `ShellView`, `ThemeMotion.cueHold`. Taking them out raises a cue for every toast and request again, and the gap "the app reads the newest snapshot only" comes back. |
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
| A row of peek shows, at its trailing edge, how long a working session has been working, or its progress when it reported one, and the chip of its state otherwise. Its second line is what its request asks or the reason its adapter gave, and without either the row has one line. | A time for every state; a second line that is always there. | `SessionRowView`, and `SessionRow` in the bridge. |
| Nothing is selected in peek until an arrow is pressed; the selection stops at the ends. | Selecting the first row when peek opens; wrapping around. | `select_session` in the reducer. |
| The Claude Code adapter names a session after the folder it runs in. | The first prompt, which can hold anything the user typed. | `#start` in the tracker of the adapter. |
| Peek opens under a resting pointer and takes no key until a click lands in it or the pointer leaves, comes back and stays. While only the ear is drawn, the region the pointer can rest on is the ear without the notch. | Arming the keys of peek 400 ms after it opens, which lets a parked pointer take the keyboard. | `interactiveRegion` in `ShellView`. |
| A list of peek longer than 320 points scrolls inside the panel and follows the selection. | A panel as tall as its list. | `ThemeSizes.peekListLimit`. |
| The protocol also gained an optional reason on a status, and the host stamps each status with its own clock. The task asked for the title only; a row and a toast need the other two to say why and for how long. | Waiting for live to add them. | `SessionChange` in `crates/protocol`, and `now` in the adapter host. |
| The time of a working session keeps counting while one of its requests is pending. | Stopping the clock while it asks. | `SessionRowView`. |
| The second line of a toast is the reason of the status, then the title of the session, then a fixed sentence. | The fixed sentence always. | `ShownToast` in `crates/application/src/mode/toast.rs`. |
| Detail shows, under its header, the reason a session waits or failed. A session that is not working shows no time. | An empty panel below the header until the protocol carries steps. | `DetailView`. |
| Only a session that is done or failed, with no pending request, can be dismissed from detail, and only after the pause of an answer. | Dismissing a session that still works, or one that asks, which would cancel a request nobody saw. | `SessionDetail::project` and the `DismissSession` arm of the reducer; `dismiss` in the presentation model. |
| The core remembers a dismissed session and brings it back when its adapter reports it working again, as the product specification says. Before, nothing did, and a dismissed session was gone until its agent restarted. | Telling the adapter about the dismissal, which needs a message the protocol does not have. | `dismissed_sessions` in the notch state and `bring_back` in the reducer. |
| A pointer that was inside a panel when it changed into a smaller one has not left while it stays where it was: a detail shorter than the peek it came from does not close under the pointer that clicked a row. There it keeps the keys a click earned and never the mouse. Back selects the row it came from, and a request that arrives under detail waits. | A region that only follows the shape, which closes the shorter panel 300 ms later; a region that remembers the largest rectangle the panel covered, built first, which let the empty space around a request take clicks and arm keys. | `regionThePointerStaysIn` in `PointerEngagement`, and the `ShowSessions` arm of the reducer. |
| Live says the activity the adapter reported, or else the title of the session, and keeps the badge of the ear after the time. | Live only for a session that reports an activity; a live without a badge, which would hide a failure next to it. | `LiveSession::promoted` in the core and `LiveView`. |
| A side of live is never wider than the canvas allows, and the canvas is 720 wide. | A canvas as wide as the display. | `liveSideLimit` in the presentation model and `ThemeSizes.canvas`. |
| The pointer rests on the whole live shape, the notch included. | Two regions, one per side. | `interactiveRegion` in `ShellView`. |
| The Claude Code adapter announces a session with its first event after it opened, so a session that waits for its first prompt is not in the notch. This answers the open question about a session before its first prompt, which live made urgent: a `claude` that was only opened would have been promoted with a running clock. | Showing it as working, as before, or as done, which would raise a toast for every `claude` that opens. | `observe` in the tracker of the adapter. |
| The activity of a session is a Blossom update, `activity_update`, with an optional progress. It is forgotten when the status changes or the adapter sends a blank one, and a progress that cannot be is ignored. | The tool calls and the plan of the Agent Client Protocol, which carry far more than one line. | `SessionChange` in `crates/protocol`, `Progress::new` in the domain. |
| The context menu is a form of panel in the core. It opens on the ear, on live, from peek and over a request panel, which comes back when it closes. A request that arrives under it waits and opens without the keys the menu had; one that is gone by then opens nothing. | A menu the presentation layer opens by itself, which would need its own rule for a request that arrives. | `PanelForm::Menu` and the `OpenMenu` and `CloseMenu` arms of the reducer. |
| `⌘Q` is not drawn next to "Quit Blossom" and does not quit from the menu: a click or return on the item does. This answers the open question about `⌘Q` in the context menu with the owner's own rule, that it never quits while the notch has the keyboard. | Drawing the key of the design and letting it quit. | `MenuView`. |
| The context menu is 240 wide and marks "Hide until something needs you" with a check while it is on. | 220, which truncates that item. | `ThemeSizes.menuWidth` and `MenuView`. |
| In the context menu nothing is selected until an arrow is pressed, the first arrow selects the first item, and the selection stops at the ends. The selected item has the accent border. "Dismiss finished sessions" is drawn at half strength, not removed, when there are none. | A first `↑` that lands on "Quit Blossom", which would make `↑ ↩` quit. | `select` in `MenuView`. |
| Once "Hide until something needs you" is turned on from the menu, the menu cannot turn it off: there is no ear. The way back is the switch the General pane of settings already has. What was decided here is how to reach that pane with nothing in the notch: opening Blossom again while it runs opens the settings window. Reasoned from how macOS delivers a reopen, not seen on a running app. | Keeping the ear while hidden, which is the opposite of hiding; a new surface, such as a menu bar item; opening settings at every launch while hiding is on. | `applicationShouldHandleReopen` in the application delegate. |
| A pointer that had the mouse keeps it while the region changes around it, so a right click on the ear lands on Blossom after peek opened there; a request that opens by itself still gives the mouse back until the pointer moves. A right click is a press, and it rests the pointer without reporting it. | Giving the mouse back for peek too, which lost the usual right click on the ear, because peek opens 150 ms after the pointer stops; keeping it under a request, where a click aimed at the app below would arm the request. | `regionChanged` in `PointerEngagement` and `secondaryPressed` in the notch panel. |
| The virtual notch is as tall as the menu bar of its screen, so live does not reach below it. The height is what the system reports for the menu bar less the one point below it: on the notched display this was written on, the system reports 33 and the notch is 32. It was not seen on a display without a notch. While the menu bar hides itself the height comes from the main menu, and it is never less than the status bar of the system. | 32 points, the value of the design, 8 more than the menu bar of most screens without a notch; the thickness of the status bar alone, which is 22. | `NotchGeometry` in the platform layer and `ThemeSizes.virtualNotchWidth`. |
| Dismissing never cancels a request: a request ends when it is answered, when the agent withdraws it or when its session closes. "Dismiss finished sessions" leaves, and does not count, a session that is done or failed and still has a pending request. | Cancelling the requests of the sessions it removes, which answered an agent with something the user never saw. | `can_be_dismissed` in the notch state and the `DismissFinishedSessions` arm of the reducer. |
| A dismissed session that raises a request comes back, with the status it last reported, and stays once that request is gone. Before, such a request was answered `cancelled` at once. | Answering `cancelled` for the user; bringing the session back only while the request lasts. | `bring_back` in the `RequestRaised` arm of the reducer and `known_session_mut` in the notch state. |

## Known gaps

Not phases, but things a task nearby should fix or at least not make worse.

- GitHub Actions does not start jobs: the account reports failed payments or a spending limit. The repository is private and its workflow runs on macOS. Nothing merged since then has run in CI.
- The Claude Code adapter announces a session with any event but its opening, also one that says nothing about work, such as the end of a compaction before the first prompt: the session is then working, and live if it is the only one working, until its next stop. Which events start a session is being reworked in the pull requests of the Claude Code adapter.
- A session does not say how many subagents it runs, so peek does not show it. The Claude Code adapter reports no activity and no progress. It does not say its folder, its branch, its steps or its output either, so detail shows its header only.
- The row in settings says "Trackpad tap when a panel opens or you approve". The tap also goes with a toast, which the label does not say, and a panel the pointer opens, peek, detail, the context menu or a request that was put off, does not tap.

- An adapter that fails to start aborts the launch of the whole core, and the app shows an error and quits.
- An adapter that speaks another protocol version or sends an invalid manifest is dropped silently. The user is never told.
- An adapter that exits is not restarted, and its sessions stay in the notch. Its pending requests do not: the host withdraws them.
- Writes to an adapter block. An adapter that stops reading its standard input can hang the thread that answers it, including the one that sends intents.
- Agent and session identifiers are not namespaced by adapter. Two adapters can collide. Request identifiers cannot: the host mints them.
- The translation from wire messages to events has tests of its own for the logo of an agent and for the messages of a session. Requests and cancellations only pass through it in the smoke tests of the adapter host.
- A message with a field of the wrong type, such as a `reason` that is a number, is skipped whole, so its status is lost with it.
- The name of an option of a request and the display name of an agent are drawn as the adapter sent them, with no limit and with the characters that hide or reorder text. The description of a request has no limit either, and it is copied into every snapshot.
- A session whose agent was never announced counts for the badge and is listed nowhere: neither the ear nor peek has a tile to put it under. If it is done or failed and holds a request, it cannot be dismissed either, since dismissing never cancels a request: it stays until its adapter withdraws the request or closes the session. The same will hold for a request of a kind the notch cannot show.
- The host reads a line of any length from an adapter before it looks at it. A line of tens of megabytes can cost it gigabytes of memory for a moment, depending on what the line holds. The plugin host has the same gap for the manifest a plugin returns: nothing limits its size or the memory of the module.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
- While the settings window has the keyboard, a pointer that armed a request panel and left does not give the keyboard back to the settings window: it takes a click. [../decisions/keys.md](../decisions/keys.md) only covers an app that is not active.
- While a shortcut is being recorded the system's own shortcuts still work, so pressing one the system acts on first triggers it and shows no reason. See [../decisions/recording.md](../decisions/recording.md).
- The command shortcut is recorded and stored, and nothing registers it with the system yet: that arrives with the command bar in phase 7. Until then only the system's own shortcuts refuse a recording; one that another app holds, or that Blossom's own menu uses, such as `⌘,`, is accepted.
- When the system refuses to add or remove Blossom as a login item, the switch still shows what the user chose, and the user is not told.
- A preference that cannot be written to the configuration file holds until the app quits, and the user is not told.
- A Claude Code that is killed or crashes sends no `SessionEnd`, so its session stays in the notch until Blossom restarts.
- The socket of the Claude Code adapter is closed to the other users of the Mac, not to the user's own processes. A process that runs as the user can post events to it, which can show a false request or withdraw a real one, and one that listens on the socket while Blossom is not running receives every hook payload and can answer a permission request with allow. Such a process can also rewrite the user's Claude Code settings; see [../decisions/socket.md](../decisions/socket.md).
