# Roadmap

What exists, what comes next, and what only the owner can decide. The end state is in [../product/vision.md](../product/vision.md).

## State today

A walking skeleton. Every layer is connected, end to end, with the least code that proves it.

| Area | Works | Missing |
|---|---|---|
| Domain | Agent identity, session (working, waiting, completed or failed), request (permission with the options offered, and question), priority | Pipelines |
| Application | Notch state, reducer, ear and pending request projections, ports, the running notch, answering a permission request with the selected option or with `cancelled`, removing a closed session at once, the preferences of settings with their defaults, changed through an intent and saved | Modes beyond idle |
| Protocol | `initialize`, `session/started`, `session/update`, `session/closed`, `session/request_permission`, `$/cancel_request`, JSON Schema | Questions, agent logos, error responses |
| Infrastructure | Adapter host over stdio, configuration file that keeps the preferences and is written when one changes, plugin loading | Restarting adapters, reporting failures, resolving `PATH` |
| Bridge | Start, subscribe, send; a snapshot of the ear, the pending requests and the preferences; bindings and xcframework | More FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click, all with the values and the motion of the approved design; the settings window in its light and dark colors, following the system or the scheme of the preferences, opened with `⌘,`, with the General, Shortcuts and About panes, whose controls change their preference through the core | Logos, every other mode, the Agents pane of settings, first launch |
| SDKs | TypeScript adapter SDK, Rust plugin SDK | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, that continues its script when its permission request is answered, and raises a second request from three agents on; with five, a session waits for the user, a request is withdrawn and a session is closed. Claude Code: its sessions and their status, from its hooks | Permission requests of Claude Code, installing its hooks, any other agent |
| Tooling | Format, lint, unused-code checks, naming check, hooks, CI | Release pipeline |

The core handles three intents, `DismissFinishedSessions`, `ResolveRequest` and `ChangePreference`. The app sends `ResolveRequest` from the request panel and `ChangePreference` from the settings window. Nothing sends `DismissFinishedSessions` yet.

## Phases

In order. A phase is ready when its file says what done means. A phase marked blocked needs the owner first.

| Phase | Goal | State | Specification |
|---|---|---|---|
| 1. Idle | Finish what idle mode shows | done | [idle.md](idle.md) |
| 2. Requests | Answer a permission request from Blossom | done | [requests.md](requests.md) |
| 3. First real adapter | Connect Claude Code | in progress: the adapter reports sessions; permissions and installing next | [adapter.md](adapter.md) |
| 4. Visual design | Apply the approved design through the theme | built; the checks left for the owner, by hand, are in the specification | [design.md](design.md) |
| 5. Settings and first launch | Configure adapters without editing JSON | in progress: the preferences are in the core, the window opens and the General pane works; Shortcuts and About are built too; Agents and first launch are left | [settings.md](settings.md) |
| 6. Remaining modes | `hidden`, `live`, `toast`, peek, detail and the context menu | ready, after phase 4; live and detail after phase 3 | [modes.md](modes.md) |
| 7. Command bar | Act on agents from the keyboard | ready, after phase 6 | [command.md](command.md) |
| 8. Pipelines | Show CI/CD runs and stages | ready, after phases 6 and 12 | [pipelines.md](pipelines.md) |
| 9. Plugins | Indicators, commands and panels from WASM plugins | ready, after phases 5, 6 and 7 | [plugins.md](plugins.md) |
| 10. Distribution | Ad hoc signed builds, Sparkle feed, a Homebrew tap | ready; updates after phase 5 | [distribution.md](distribution.md) |
| 11. Windows and Linux | Native apps on the same core | later | none yet |
| 12. Logos | Agents and plugins show their own logo | ready, after phase 3 | [logos.md](logos.md) |

Phases 3 and 4 can run in parallel: one works in the core and the adapters, the other in the theme. Phase 12 edits the same manifest as phase 3, so it follows it.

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
| The `amp` of Simple Icons is the logo of AMP, the web framework, not of the Amp agent, so the catalog leaves it out. Should the catalog take the mark of Amp from its maker? | Amp showing a logo instead of initials |
| Several names stand for a product and carry the mark of its maker or of a sibling. `codex` is the logo of OpenAI, whose official assets hold no mark of Codex alone. `claude`, for Claude Code, is the Claude mark, while Simple Icons has a separate `claudecode`. `xcode`, for Xcode Cloud, is the Xcode icon, and `jetbrains`, for JetBrains AI, the company logo. Are these the marks wanted? A name never changes once adapters refer to it. | Nothing yet; the names of the catalog, before a release publishes them |
| May Blossom ship marks whose owners ask for permission first? [../decisions/logos.md](../decisions/logos.md) says a logo enters the catalog only when its license allows shipping it. Cloudflare asks for written permission for its logo, Apple does not let others use its icons, which covers `xcode`, and Simple Icons took the logo of OpenAI out because the permission OpenAI gives cannot be passed on. The guidelines of the other owners were not read. The choices are to accept the risk and replace that decision, to take those entries out, or to ask for permission; [../trademarks.md](../trademarks.md) has what is known. | Merging the catalog, and the first release that ships it |
| The catalog task puts the trademark notice in the licenses of the About pane. It ships in the app and is in [../trademarks.md](../trademarks.md), but the pane only has a Licenses link, and what that link opens is the question about the About pane below. Until it is answered no user sees the notice or its credits without opening the app bundle. | The notice in the About pane, the last part of the catalog task of phase 12 |
| How does a question request travel in the protocol, and what can the user answer? | Questions |
| What does "always allow" do when Claude Code suggests no rule to add, as for a file it creates in the project? | "Always allow" for those requests, in phase 3 |
| Should a `claude -p` run, which opens and closes within seconds, appear in the notch? | Nothing; phase 3 shows them |
| Should the Claude Code hooks reach the adapter over a local TCP port, as built, or over a socket in the user's folder with command hooks? The port is simpler and faster; the socket keeps other users of the Mac out. | Nothing; hardening the Claude Code adapter |
| What does a session show before its first prompt, and after `/clear` or a resume? Today it counts as working, with no badge. | Nothing today; live mode in phase 6 |
| How long may the description of a request grow before it scrolls, and what signals that there is more? | Nothing; the request panel |
| Should Blossom sit above other notch apps? Today it is one level above the menu bar. | Nothing; visible when another notch app runs |
| How are adapter commands resolved for an app launched from Finder? | Phase 5 |
| Opening at login is on by default and never asked. Should Blossom add itself to the login items the first time it runs, and put itself back at every launch when the user took it out in System Settings? Today it tells the system only when the switch changes, so a fresh install shows the switch on without being a login item. | Nothing; the default of opening at login, with first launch in phase 5 |
| While a shortcut is being recorded, should Blossom turn the system's own shortcuts off, so that pressing one of them shows why it is refused instead of triggering it? | Nothing; the Shortcuts pane |
| What do "the licenses" in the About pane link to? Today the link opens the `LICENSE` file of the repository; a page with the licenses of what Blossom ships does not exist. | Nothing; the About pane |
| Should `⌘Q` quit Blossom while the settings window has the keyboard? The main menu has no Quit yet: with it, `⌘Q` over an armed request panel would quit Blossom too, unless the item only works while the app is active. | Nothing; today Blossom quits from the context menu of phase 6, which is not built |
## Known gaps

Not phases, but things a task nearby should fix or at least not make worse.

- An adapter that fails to start aborts the launch of the whole core, and the app shows an error and quits.
- An adapter that speaks another protocol version or sends an invalid manifest is dropped silently. The user is never told.
- An adapter that exits is not restarted, and its sessions stay in the notch. Its pending requests do not: the host withdraws them.
- Writes to an adapter block. An adapter that stops reading its standard input can hang the thread that answers it, including the one that sends intents.
- Agent and session identifiers are not namespaced by adapter. Two adapters can collide. Request identifiers cannot: the host mints them.
- The translation from wire messages to events has no tests of its own. Only the smoke tests of the adapter host pass through it.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
- While the settings window has the keyboard, a pointer that armed a request panel and left does not give the keyboard back to the settings window: it takes a click. [../decisions/keys.md](../decisions/keys.md) only covers an app that is not active.
- The command shortcut is recorded and stored, and nothing registers it with the system yet: that arrives with the command bar in phase 7. Until then only the system's own shortcuts refuse a recording; one that another app holds, or that Blossom's own menu uses, such as `⌘,`, is accepted.
- When the system refuses to add or remove Blossom as a login item, the switch still shows what the user chose, and the user is not told.
- A preference that cannot be written to the configuration file holds until the app quits, and the user is not told.
- A Claude Code that is killed or crashes sends no `SessionEnd`, so its session stays in the notch until Blossom restarts.
- The hook port of the Claude Code adapter is not authenticated. Any process of any user of the Mac can post events to it, and whoever binds the port while Blossom is not running receives every hook payload. A socket in the user's own folder, reached by a command hook, would close that; it is an open question for the owner.
