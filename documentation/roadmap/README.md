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
| Bridge | Start, subscribe, send; a snapshot of the mode, the ear and the preferences, with the logo of each tile; bindings and xcframework | Reporting a signal; more FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click, all with the values and the motion of the approved design; the settings window in its light and dark colors, following the system or the scheme of the preferences, opened with `⌘,`, with the General, Shortcuts and About panes, whose controls change their preference through the core | Logos, every other mode, the Agents pane of settings, first launch |
| SDKs | TypeScript adapter SDK, Rust plugin SDK | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, the first with a logo from the catalog, the second with its own and the rest with none, that continues its script when its permission request is answered, and raises a second request from three agents on; with five, a session waits for the user, a request is withdrawn and a session is closed. Claude Code: its sessions and their status, from its hooks, under the `claude` logo of the catalog | Permission requests of Claude Code, installing its hooks, any other agent |
| Tooling | Format, lint, unused-code checks, naming check, hooks, CI | Release pipeline |

The core handles the intents `DismissFinishedSessions`, `ResolveRequest` and `ChangePreference`, and the ones that move the notch between modes: the pointer that engaged, rested or moved away, the next request, later, and opening a session. The app sends `ResolveRequest`, the next request and later from the request panel, the engaged pointer from the notch window, and `ChangePreference` from the settings window. Nothing sends `DismissFinishedSessions`, the resting pointer or a signal yet.

## Phases

In order. A phase is ready when its file says what done means. A phase marked blocked needs the owner first.

| Phase | Goal | State | Specification |
|---|---|---|---|
| 1. Idle | Finish what idle mode shows | done | [idle.md](idle.md) |
| 2. Requests | Answer a permission request from Blossom | done | [requests.md](requests.md) |
| 3. First real adapter | Connect Claude Code | in progress: the adapter reports sessions; permissions and installing next | [adapter.md](adapter.md) |
| 4. Visual design | Apply the approved design through the theme | built; the checks left for the owner, by hand, are in the specification | [design.md](design.md) |
| 5. Settings and first launch | Configure adapters without editing JSON | in progress: the preferences are in the core, the window opens and the General pane works; Shortcuts and About are built too; Agents and first launch are left | [settings.md](settings.md) |
| 6. Remaining modes | `hidden`, `live`, `toast`, peek, detail and the context menu | in progress: the core decides the mode; the views of each mode are next | [modes.md](modes.md) |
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
| What does "always allow" do when Claude Code suggests no rule to add, as for a file it creates in the project? | "Always allow" for those requests, in phase 3 |
| Should a `claude -p` run, which opens and closes within seconds, appear in the notch? | Nothing; phase 3 shows them |
| Should the Claude Code hooks reach the adapter over a local TCP port, as built, or over a socket in the user's folder with command hooks? The port is simpler and faster; the socket keeps other users of the Mac out. | Nothing; hardening the Claude Code adapter |
| What does a session show before its first prompt, and after `/clear` or a resume? Today it counts as working, with no badge. | Nothing today; live mode in phase 6 |
| How long may the description of a request grow before it scrolls, and what signals that there is more? | Nothing; the request panel |
| Should Blossom sit above other notch apps? Today it is one level above the menu bar. | Nothing; visible when another notch app runs |
| How are adapter commands resolved for an app launched from Finder? | Phase 5 |
| Opening at login is on by default and never asked. Should Blossom add itself to the login items the first time it runs, and put itself back at every launch when the user took it out in System Settings? Today it tells the system only when the switch changes, so a fresh install shows the switch on without being a login item. | Nothing; the default of opening at login, with first launch in phase 5 |
| While a shortcut is being recorded, should Blossom turn the system's own shortcuts off, so that pressing one of them shows why it is refused instead of triggering it? | Nothing; the Shortcuts pane |
| Should `⌘Q` quit Blossom while the settings window has the keyboard? The main menu has no Quit yet: with it, `⌘Q` over an armed request panel would quit Blossom too, unless the item only works while the app is active. | Nothing; today Blossom quits from the context menu of phase 6, which is not built |
## Decided while the owner was away

The owner delegated these while phase 6 was built. Each one is the most conservative option and easy to undo. They are his to confirm or change; until then they are what the app does.

| Decided | Discarded | To revert |
|---|---|---|
| The toast for "needs you" is raised by a session that waits without a request, and it leaves after its time like the others. A request never raises one: its panel opens by itself. | A toast for a request that arrives while another panel is open. | In the reducer, queue a toast in the `RequestRaised` arm when the panel does not open. |
| A toast waits while a panel is open and is shown when it closes. | A toast that takes the place of an open panel. | The order in `Mode::from` in `crates/application/src/mode/mod.rs`. |
| A toast that stopped being true before its turn is dropped, and so is one that waited when the notch became concealed. | Showing it late, or once the notch is back. | `settle` and `is_still_true` in `crates/application/src/reducer.rs`. |
| Exactly one working session is live whatever the others are, and a session with a pending request does not count as working. | Live only while nothing else is in the ear. | `LiveSession::promoted` in `crates/application/src/mode/live.rs`. |
| With a request pending, the pointer on the ear opens the request panel and peek does not open. | Peek opening there, with the request one click away. | The check on the shown request in the `RestPointer` arm of the reducer. |
| A request that arrives while peek or detail is open leaves it open; its panel opens when that one closes. | The request panel taking the place of peek under the pointer. | The `RequestRaised` and `MovePointerAway` arms of the reducer. |
| Opening the row of a session with a pending request shows that request, not its detail. | Detail first, with the request reached from there. | The `OpenSession` arm of the reducer. |
| Detail closes once the pointer is away, like peek. | A detail panel that stays until a key closes it. | The `MovePointerAway` arm of the reducer. |
| Hidden draws what idle draws with nothing running, so a screen without a notch keeps its virtual notch. | Drawing nothing at all there. | `visibleEar` in the presentation model and the surface of `ShellView`. |
| The interactive region exists whenever the ear is drawn, so the pointer is watched as long as a session exists. | A region only while a request is pending, with the app deciding what the pointer may open. | `interactiveRegion` in `ShellView`; see [../decisions/keys.md](../decisions/keys.md). |
| The catalog leaves out the two logos whose owners are known to ask for permission first: Cloudflare, whose guidelines require written permission, and Xcode, an icon of Apple. [../decisions/logos.md](../decisions/logos.md) already says a logo enters the catalog only when its terms allow shipping it. Their adapters can send the logo. | Shipping the whole approved list and accepting the risk; asking the owners for permission, which only the owner of Blossom can do. | Add the entry to `apps/macos/resources/logos/catalog.json`, to the list in `apps/macos/tests/catalog.swift` and to the tables of [../design/logos.md](../design/logos.md) and [../trademarks.md](../trademarks.md). |
| `codex` stays in the catalog, as the owner decided before he left. What he may not have known: Simple Icons took the logo of OpenAI out because the permission OpenAI gives cannot be passed on, and OpenAI's terms say to use its logo exactly as provided. [../trademarks.md](../trademarks.md) quotes both. | Taking it out against an explicit decision of the owner. | Delete the entry from the same four places. |
| The guidelines behind the other 32 logos were not read one by one; they ship as the approved list has them, with the source and the license on record of each in [../trademarks.md](../trademarks.md). | Holding the whole catalog back until each is read. | Take out an entry, as above, when its owner's terms turn out not to allow it. |
| Amp is not in the catalog: the `amp` of Simple Icons is the logo of AMP, the web framework, not of the Amp agent. | Shipping that entry under the name; taking a mark of Amp from its maker without knowing its terms. | Add the right shape as `amp`, in the same four places. |
| Catalog names keep the marks the approved tables give them, also where the mark is the maker's and not the product's: `codex` is the logo of OpenAI, `claude` the Claude mark although Simple Icons has a separate `claudecode`, `jetbrains` the company logo. | Renaming entries or swapping marks on the tables' behalf. | Before a release publishes the names, change the shape under a name; after it, a name never changes, so add a new one. |
| The Licenses link of the About pane opens [../licenses.md](../licenses.md), a page that names the license of Blossom, of its font and of its logos, with the trademark notice one link away. | Leaving the link on the `LICENSE` file, where the notice the catalog task asks for cannot be reached; a fourth link, which the design does not have. | `SettingsLinks.licenses` in `apps/macos/sources/presentation/settings/links.swift`. |
| A `logo` carries exactly one form, a name or path data; one with both is dropped and the agent or the plugin stays. | Letting the path win, as the order of sources in the design could be read. | The enum in `crates/protocol/src/logo.rs` and the type in `sdks/adapter/source/protocol/manifest.ts`. |
| The mock gives its fictional first agent the `claude` logo, because the specification asks for a mock agent with a catalog logo and every entry is the mark of a real product. | A made-up entry in the catalog only for the mock. | The manifest in `adapters/mock/source/main.ts`. |

## Known gaps

Not phases, but things a task nearby should fix or at least not make worse.

- An adapter that fails to start aborts the launch of the whole core, and the app shows an error and quits.
- An adapter that speaks another protocol version or sends an invalid manifest is dropped silently. The user is never told.
- An adapter that exits is not restarted, and its sessions stay in the notch. Its pending requests do not: the host withdraws them.
- Writes to an adapter block. An adapter that stops reading its standard input can hang the thread that answers it, including the one that sends intents.
- Agent and session identifiers are not namespaced by adapter. Two adapters can collide. Request identifiers cannot: the host mints them.
- The translation from wire messages to events has tests of its own only for the logo of an agent. For the rest, only the smoke tests of the adapter host pass through it.
- The host reads a line of any length from an adapter before it looks at it. A line of tens of megabytes can cost it gigabytes of memory for a moment, depending on what the line holds. The plugin host has the same gap for the manifest a plugin returns: nothing limits its size or the memory of the module.
- [../licenses.md](../licenses.md) does not list the licenses of Sparkle or of the Rust crates compiled into the core. That inventory belongs with the first release.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
- While the settings window has the keyboard, a pointer that armed a request panel and left does not give the keyboard back to the settings window: it takes a click. [../decisions/keys.md](../decisions/keys.md) only covers an app that is not active.
- The command shortcut is recorded and stored, and nothing registers it with the system yet: that arrives with the command bar in phase 7. Until then only the system's own shortcuts refuse a recording; one that another app holds, or that Blossom's own menu uses, such as `⌘,`, is accepted.
- When the system refuses to add or remove Blossom as a login item, the switch still shows what the user chose, and the user is not told.
- A preference that cannot be written to the configuration file holds until the app quits, and the user is not told.
- A Claude Code that is killed or crashes sends no `SessionEnd`, so its session stays in the notch until Blossom restarts.
- The hook port of the Claude Code adapter is not authenticated. Any process of any user of the Mac can post events to it, and whoever binds the port while Blossom is not running receives every hook payload. A socket in the user's own folder, reached by a command hook, would close that; it is an open question for the owner.
