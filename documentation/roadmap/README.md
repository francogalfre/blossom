# Roadmap

What exists, what comes next, and what only the owner can decide. The end state is in [../product/vision.md](../product/vision.md).

## State today

A walking skeleton. Every layer is connected, end to end, with the least code that proves it.

| Area | Works | Missing |
|---|---|---|
| Domain | Agent identity with its logo, a name from the catalog or path data that passed the check, session (working, waiting, completed or failed), request (permission with the options offered, and question), priority | Pipelines |
| Application | Notch state, reducer, ear, mode and pending request projections, ports, the running notch, answering a permission request with the selected option or with `cancelled`, removing a closed session at once, the preferences of settings with their defaults, changed through an intent and saved, the mode of the notch with its queue of toasts and its open panel | The mode `command`; what live, peek and detail show |
| Protocol | `initialize`, `session/started`, `session/update`, `session/closed`, `session/request_permission`, `$/cancel_request`, an optional logo in the manifest of an agent and of a plugin, JSON Schema | Questions, error responses |
| Infrastructure | Adapter host over stdio, configuration file that keeps the preferences and is written when one changes, plugin loading that returns the name and the logo of a plugin | Restarting adapters, reporting failures, resolving `PATH` |
| Bridge | Start, subscribe, send, report a signal; a snapshot of the mode, the ear, the latest cue and the preferences, with the logo of each tile; bindings and xcframework | More FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click, the toast with its sound and trackpad tap, hiding until something needs you and behind a full screen app, all with the values and the motion of the approved design; the settings window in its light and dark colors, following the system or the scheme of the preferences, opened with `⌘,`, with the General, Shortcuts and About panes, whose controls change their preference through the core | Logos, live, peek, detail, the context menu, the Agents pane of settings, first launch |
| SDKs | TypeScript adapter SDK, Rust plugin SDK | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, the first with a logo from the catalog, the second with its own and the rest with none, that continues its script when its permission request is answered, and raises a second request from three agents on; with five, a session waits for the user, a request is withdrawn and a session is closed. Claude Code, from its hooks, under the `claude` logo of the catalog: its sessions and their status, and its permission requests, answered from Blossom. Installing the hooks is documented in `adapters/claude/README.md`. Gemini CLI, from its hooks, under the `gemini` logo of the catalog: its sessions and their status, and its confirmations as a session that waits for the user, answered in Gemini CLI; built from its source and documentation and not run against a real Gemini CLI. Installing its hooks is documented in `adapters/gemini/README.md` | Any other agent |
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
| 9. Plugins | Indicators, commands and panels from WASM plugins | ready, after phases 5, 6 and 7 | [plugins.md](plugins.md) |
| 10. Distribution | Ad hoc signed builds, Sparkle feed, a Homebrew tap | ready; updates after phase 5 | [distribution.md](distribution.md) |
| 11. Windows and Linux | Native apps on the same core | later | none yet |
| 12. Logos | Agents and plugins show their own logo | in progress: the manifests of an agent and of a plugin carry a logo, and the logo of an agent reaches the tile record; the catalog and the tile that draws a logo each have a pull request | [logos.md](logos.md) |
| 14. Gemini CLI | Connect Gemini CLI | built from its source and documentation; Gemini CLI could not be run here, so every check against a real Gemini CLI is left to the owner | [gemini.md](gemini.md) |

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
| The hooks of the Claude Code adapter ignore the user's curl configuration: every command runs `/usr/bin/curl -q`. | Honouring `~/.curlrc` and its siblings, a proxy included. | Drop the flag from the commands of `adapters/claude/settings.json`, which reopens the hole: a line of such a file can make a hook print a decision. |
| Always is offered only when every rule Claude Code suggests names one tool and has content beyond wildcards. | Offering it for a rule that allows a whole tool. | Accept a rule without content in `adapters/claude/source/hook/rule.ts`. |
| The title of a Claude Code request shows control and reordering characters as their escapes, and the other fields of a shell command before it. | Showing the text as Claude Code sent it. | `adapters/claude/source/hook/title.ts`. |
| A full screen app in front means the active app presents itself in native full screen. An app that only hides the menu bar does not count. | Counting every app that hides the menu bar. | `Frontmost` in the platform layer. |
| Hiding in full screen follows the active app, not the display of the notch: with two displays it can hide for a full screen app on the other one, and stay for one on its own display while another app is active. | Looking at the Space of the notch's own display, which the system does not publish. | `Frontmost` in the platform layer. |
| The menu bar that the pointer brings down in full screen does not bring the notch back. | Showing the notch with the menu bar. | `Frontmost` in the platform layer. |
| `⌘Q` quits Blossom while the settings window is open and the notch does not have the keyboard. The owner decided that it does not quit while the notch has it, and that quitting is explicit; a `⌘Q` pressed in Blossom's own window is taken as explicit. This is not the most cautious option: it is what a Mac app does in its own window. | A "Quit Blossom" item without a key, reached only with a click, which is the most cautious. | The key equivalent of the item in `apps/macos/sources/platform/menu/application.swift`; see [../decisions/quit.md](../decisions/quit.md). |
| The system's shortcuts are not turned off while a shortcut is recorded. The owner asked for it unless the only way needs a permission that raises a dialog. The public call needs the Accessibility permission by its header and by a reading of its code; that was taken as true without running it. A private call of the window server may work without the permission, and it was left out. | Calling the public one anyway; asking for the permission; the private call, which is an open question above. | Build it as [../decisions/recording.md](../decisions/recording.md) describes, in `apps/macos/sources/platform/shortcut/recorder.swift`. |
| A headless run of Claude Code is recognised by the entrypoint `sdk-cli`, which Claude Code sets for its hooks, and never reaches Blossom: every hook command tests for it and ends before it posts anything. The owner decided that a `claude -p` run does not appear and left how to tell one apart. | Leaving headless runs visible as a known gap, or guessing by how long a session lives. | Remove the test from the commands of `adapters/claude/settings.json`. |
| The Claude Code adapter asks every five seconds whether the process of each session still exists, and closes the sessions whose process is gone: a Claude Code that is killed or crashes sends no `SessionEnd`. Every hook names a process in a header, `Blossom-Process`: the one Claude Code gives in `CLAUDE_PID`, else the parent of the hook shell. In headless runs that was Claude Code itself; an interactive session, the desktop app and the IDE extensions were not looked at. A process identifier the system reused keeps a dead session a while longer, and the other limits are in `adapters/claude/README.md`. | Leaving them until Blossom restarts, or expiring a session by inactivity. | The check in `adapters/claude/source/main.ts`. |
| After a turn of Claude Code in which a subagent finished, done waits one second for the turn the session starts by itself, so a session with a quick subagent is done once. A turn that the session follows with no turn of its own is done a second late. | Reporting done twice, or counting task notifications, which are not in every payload. | The grace in `adapters/claude/source/session/tracker.ts`. |
| A tool of Claude Code that ran settles one permission request: the one allowed in Blossom if there is one, else the oldest pending request for that call. Of two identical calls that wait at once, the second stays in the panel until it is answered. | Withdrawing every matching request, which took the second out of the panel while Claude Code still waited for its answer. | `adapters/claude/source/permission/pending.ts`. |
| Gemini CLI reaches the adapter through its hooks, posted to a socket in the user's folder like Claude Code's. | Its Agent Client Protocol mode, `gemini --acp`, which is real and lets the client answer confirmations, but sees only the sessions the client starts and prompts itself, never one typed in a terminal. | Build a proxy that an ACP editor launches in place of `gemini --acp`; see [gemini.md](gemini.md). |
| A confirmation of Gemini CLI shows as a session that waits for the user, with no request panel: you answer it in Gemini CLI. No hook can approve a tool call: `BeforeTool` runs before the policy and can only refuse, and the `Notification` hook that comes with the dialog decides nothing. | Holding `BeforeTool` for every call to ask Blossom, which would ask for every read and still leave the dialog of the terminal after an allow. | Nothing to revert; answering needs the ACP proxy or a change in Gemini CLI. |
| A headless run of Gemini CLI, `gemini -p`, shows in the notch while it runs. Its hooks carry nothing that tells it from a session in the terminal, so the rule the owner set for `claude -p` cannot be applied. | Guessing from how long a session lives. | Nothing to revert; a test in the hook commands would need a signal Gemini CLI does not give. |
| A turn of Gemini CLI that fails on a model error shows as done. `AfterAgent` fires after a failed request as after one that worked, and only `AfterModel`, a hook on every streamed chunk, could tell them apart. | Reporting a failure when the response is `[no response text]`, which a turn that only called tools can also give, and a hook per chunk. | The `AfterAgent` arm of `statusAfter` in `adapters/gemini/source/session/tracker.ts`. |
| The Gemini CLI tile takes the logo `gemini` of the catalog on `#8e75b2`, the background the catalog suggests, with a black mark, which contrasts more with it than white. | White, which reads less on that purple. | The manifest in `adapters/gemini/source/main.ts`. |
| The Gemini CLI adapter uses the hook socket that the Codex pull request moves into the SDK, taken as the same commit, unchanged, so the two pull requests carry one move. | A copy of the socket code in `adapters/gemini`. | Copy `sdks/adapter/source/hook` back into each adapter. |
| Every hook of Gemini CLI sends all that its commands write, on both streams, to `/dev/null`. Gemini CLI reads standard error when standard output is empty and takes text it cannot read as JSON as a message or a decision, and these hooks have nothing to say. | Discarding only the body, as the observations of Claude Code do, which leaves what a process on the socket answers, an error of `curl` or the trace of `bash` for Gemini CLI to read. | The redirection in the commands of `adapters/gemini/settings.json`. |
| A hook of Gemini CLI sends only the identifier of its session, from `GEMINI_SESSION_ID`, and the name of its event, never the payload Gemini CLI gives it, which holds prompts, file contents and command output. An identifier that is not a short word of safe characters is not sent, so a session started with an unusual `--session-id` does not show. | Posting the whole payload, as the Claude Code hooks do, which a process that takes the socket while Blossom is closed would read. | Post the payload again with `--json @-` in `adapters/gemini/settings.json`. |
| While a Gemini CLI session waits for a confirmation, `BeforeTool` does not make it working: it can be another call of the same batch. `AfterTool` still does, also for another call, so a session can show working while a dialog is open. | Ending the wait on any tool event, or never before the next prompt. | The `BeforeTool` arm of `statusAfter` in `adapters/gemini/source/session/tracker.ts`. |
| One session tries the Gemini CLI hooks through `GEMINI_CLI_SYSTEM_DEFAULTS_PATH`, which adds them as the settings layer with the lowest precedence. Gemini CLI has no `--settings`. For that session the file stands in for the system defaults of the Mac, which most Macs do not have. | `GEMINI_CLI_SYSTEM_SETTINGS_PATH`, which stands in for the system settings, a layer that managed Macs use and that overrides the user's. | The command in `adapters/gemini/README.md`. |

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
- The host reads a line of any length from an adapter before it looks at it. A line of tens of megabytes can cost it gigabytes of memory for a moment, depending on what the line holds. The plugin host has the same gap for the manifest a plugin returns: nothing limits its size or the memory of the module.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
- While the settings window has the keyboard, a pointer that armed a request panel and left does not give the keyboard back to the settings window: it takes a click. [../decisions/keys.md](../decisions/keys.md) only covers an app that is not active.
- While a shortcut is being recorded the system's own shortcuts still work, so pressing one the system acts on first triggers it and shows no reason. See [../decisions/recording.md](../decisions/recording.md).
- The command shortcut is recorded and stored, and nothing registers it with the system yet: that arrives with the command bar in phase 7. Until then only the system's own shortcuts refuse a recording; one that another app holds, or that Blossom's own menu uses, such as `⌘,`, is accepted.
- When the system refuses to add or remove Blossom as a login item, the switch still shows what the user chose, and the user is not told.
- A preference that cannot be written to the configuration file holds until the app quits, and the user is not told.
- The hooks of the Claude Code adapter skip a session whose entrypoint is `sdk-cli`. The values the desktop app and the IDE extensions report are not verified: Claude Code keeps `claude-desktop` or `claude-vscode` when it is started with one, in `claude --init-only` and `claude -p`, but if an app reports `sdk-cli`, its sessions do not show. A headless run started where another entrypoint is already set keeps it and still shows. An interactive session started where `sdk-cli` is already set may never show; that was not tried. A terminal session reported `cli`, seen once. Only `sdk-cli` is skipped, and what a program that runs Claude Code through the Agent SDK reports was not looked at. The check is step 11 of "Checks by hand" in `adapters/claude/README.md`.
- The Gemini CLI adapter was never run against a real Gemini CLI: it is not installed on the Mac it was built on. Its payloads are written from the source of Gemini CLI 0.71.1, and "Checks by hand" in `adapters/gemini/README.md` lists what is left to see.
- A confirmation of Gemini CLI cannot be answered from Blossom: its session shows amber and the user answers in Gemini CLI. After a denial, after `esc` and after a failed turn Gemini CLI reports nothing distinct, so the session stays amber, stays working, or shows done, until the next prompt. See [gemini.md](gemini.md).
- A headless run of Gemini CLI, `gemini -p`, shows in the notch: its hooks say nothing that tells it from a terminal session.
- `/resume` inside a running Gemini CLI session switches its identifier without ending the old one, so the old tile stays until Gemini CLI exits or the user dismisses it, and so does choosing to keep the fallback model after a quota error. Read in the source, not seen.
- The socket of the Claude Code adapter is closed to the other users of the Mac, not to the user's own processes. A process that runs as the user can post events to it, which can show a false request or withdraw a real one, and one that listens on the socket while Blossom is not running receives every hook payload and can answer a permission request with allow. Such a process can also rewrite the user's Claude Code settings; see [../decisions/socket.md](../decisions/socket.md).
