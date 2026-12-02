# Phase 5: settings and first launch

## Goal

A user sets Blossom up without editing a JSON file.

## Scope

The settings window of [../design/settings.md](../design/settings.md) and the first launch of [../design/panels.md](../design/panels.md).

Start after phases 2 and 4. The Agents pane and the agents step of first launch show real adapters, so they are most useful after phase 3.

## Out of scope

The Plugins pane, which belongs to phase 9 and is built there: see [plugins.md](plugins.md). Checking for updates for real, which belongs to distribution: the button and the switch exist and do nothing yet.

## Tasks

### Preferences in the core

Done. The preferences of the General pane came first; the command shortcut and checking for updates automatically came with their panes. How it works is in [../decisions/preferences.md](../decisions/preferences.md).

- Layers: application, infrastructure, bridge.
- The configuration gains the preferences of the General pane, each with the default of the specification. The core owns them: it reads them, changes them through intents, writes them back, and notifies observers. The app never writes the file.
- Done when: a reducer test covers changing a preference; a change survives a restart; a missing or older file yields the defaults.

### The window

Built: the window, its sidebar with the General, Shortcuts and About items, the frame of a pane, the light and dark colors and following the system or the Theme preference. `⌘,` opens it through the main menu, which only works while Blossom has the keyboard, as [../product/notch.md](../product/notch.md) says under Context menu. The same menu holds "Quit Blossom", see [../decisions/quit.md](../decisions/quit.md). The sidebar has the Agents and Plugins items too, each with how many it lists. The context menu of phase 6 opens it with its Settings entry.

- Layers: platform, presentation, theme.
- A standard window with the sidebar and the four panes, in the light and dark window colors, following the system or the Theme preference. Opened from the context menu and with `⌘,`. Unlike the notch, this window takes focus: the user asked for it.
- Done when: both themes match the specification; every control is reachable by keyboard and labeled for VoiceOver; every string comes from the String Catalog.

### General

Built. Every row of the table sends `ChangePreference` and shows what the core answers.

- **Takes effect at once:** the theme, the accent, the screen the notch lives on, and opening at login. The app is added to or removed from the login items when the switch changes. The switch starts off, and what a release build does when it starts is in [../decisions/login.md](../decisions/login.md).
- **Since phase 6:** hiding in full screen apps, hiding over apps that fill the screen, hiding until something needs you, and the sounds and the trackpad tap of a cue take effect, the tap on approving a request included.

- Layers: presentation, platform.
- Each row changes its preference through an intent and takes effect at once: opening at login, the screen the notch lives on, hiding in full screen apps, hiding until something needs you, the theme and the accent. Sounds and haptics store their preference; playing them belongs to the phase that builds each mode.
- Done when: every row of the General table in the specification works and persists.

### Agents

Built in the core: the adapters are in the notch state with their status and the reason one stopped, the intents turn one on and off, add one, remove one and start one again, the list is saved, and the snapshot carries one record per adapter. How it works is in [../decisions/lifecycle.md](../decisions/lifecycle.md). The pane is built: one row per adapter with its tile, its name, its command and what it is doing, a switch, "Remove" while it is off, the reason and "Start again" when it stopped, "Add agent" with a row to type the command, and the footer with its two links. What the design does not give is in "Built choices" of [../design/tokens.md](../design/tokens.md), and the provisional decisions under "Provisional decisions" in [README.md](README.md#provisional-decisions).

The pane was rendered off screen in both themes and compared with the design, its model has tests, and a test drives the real core through the bridge: list, add, remove, turn off, and the same file after a restart. Not tried by hand with a pointer or a keyboard. Left to try: that the field takes the keyboard when the row opens and `esc` closes it; where the keyboard focus goes after "Add" or "Cancel"; that every point of "Add agent" answers a click so close to the title bar; the scrolling of a long list; "Edit the configuration file"; and VoiceOver.

- Layers: application, infrastructure, bridge, presentation.
- The pane lists the configured adapters with their status, turns each on and off, adds one by its command and removes one. An adapter that stops says why: the core must report a failed launch, an incompatible protocol version or an invalid manifest instead of dropping the adapter silently, which closes three of the known gaps in [README.md](README.md).
- Adapter commands resolve for an app launched from Finder. Built, as [../decisions/commands.md](../decisions/commands.md) says. The decision is provisional, under "Provisional decisions" in [README.md](README.md#provisional-decisions).
- The tiles of this pane draw logos. The catalog of logos reaches a view through the environment, and the composition root gives it to the notch and to the settings window, so a tile whose logo is a name shows it in both. Nothing tests that it reaches the pane: without it such a tile shows initials.
- Done when: turning an adapter off ends its process and removes its sessions; a stopped adapter shows its reason; the list survives a restart.

### Shortcuts and About

Built, with two preferences more in the core: the command shortcut, `⌥ Space` by default, and checking for updates automatically, off by default.

- **Shortcuts.** Clicking the keycaps records the next key pressed with `⌘`, `⌃` or `⌥`; `esc` or leaving the window cancels. A shortcut the system already uses is refused with a sentence under the group, when the key press reaches Blossom at all. This part is reasoned from how macOS delivers keys and is not tried by hand: the system should act on most of its own shortcuts, such as Spotlight's, before any app sees them, so those would simply not be recorded and no sentence would show. The "done when" below is met only for the system shortcuts that do reach the app, and neither half is tried by hand. Turning the system's shortcuts off while recording would close that. The maintainer decided for it, unless the only way takes a permission of the system. It is not built: why is in [../decisions/recording.md](../decisions/recording.md). A key that has no name to show, such as Home, keeps the recorder waiting. The recorded shortcut is stored and shown, and the command bar of [command.md](command.md) registers it with the system and reports one that another app holds, see [../decisions/registration.md](../decisions/registration.md). VoiceOver is told when the sentence under the group appears, as for the two notes of [What settings could not do](#what-settings-could-not-do).
- **About.** The version, "Open source, MIT", the three links, the switch, which stores its preference, and "Check for Updates…", which is disabled until distribution. The mark stands in for the app icon, which is not in the bundle yet.

- Layers: application, infrastructure, bridge, platform, presentation.
- Shortcuts records the global shortcut and lists the fixed request keys. About shows the icon, the version and the links.
- Done when: a recorded shortcut replaces the default and persists; a shortcut already taken by the system is refused with a reason. The second half stays met only for the system shortcuts whose key press reaches Blossom, by [../decisions/recording.md](../decisions/recording.md).

### First launch

Built, in the three steps of the design: welcome, agents and keyboard. How it works is in [../decisions/introduction.md](../decisions/introduction.md). The core starts it when there is no configuration and writes the first one at once, so it never runs twice. The agents step lists Claude Code, Codex, Gemini CLI, Cursor and OpenCode with whether each is installed, and "Continue" connects the marked ones, see [../decisions/connecting.md](../decisions/connecting.md). The keyboard step ends when the user presses the global shortcut of [command.md](command.md), or skips. Opening at login is offered only in the General pane.

The core has reducer tests, a test goes through the real core with a temporary home folder, the editing of the files of each agent has tests with ugly files, and the three steps and the Agents pane were rendered off screen. Not tried by hand with a pointer, a key or a real agent; the steps are in [checks.md](checks.md).

- Layers: application, infrastructure, bridge, presentation.
- With no configuration, Blossom opens the three panels of the specification from the notch. The agents step lists the adapters Blossom knows how to launch and whether each agent is installed. The keyboard step finishes when the user presses the shortcut, or skips. Opening at login is not offered there.
- Done when: a fresh install reaches a working notch without a window and without a file edited by hand; first launch never runs twice; skipping at any step leaves a usable app; opening at login is on only for a user who turned it on in settings.

### What settings could not do

Built, for two things that used to fail without a word.

- **A change that cannot be written.** The configuration store reports a write that failed. The notch puts that in the state, the snapshot carries it, and the sidebar shows a "Not saved" chip with one sentence above About, in every pane. The change itself stays in force until Blossom quits. The next change writes again the part that is behind, the preferences, the list of adapters or the settings of the plugins, and the notice leaves once none is. VoiceOver is told when it appears.
- **A login item the system refuses.** The login item of the platform layer remembers whether its last request was refused: the request failed and the system does not have what the switch says. The General pane says so under the Notch group, and VoiceOver is told. The switch stays as the user set it.

Both were rendered off screen in light and dark, and have tests: the reducer, the running notch with a store that refuses one part or another, the preferences, the adapters or the settings of the plugins, seen through an observer, the file store with a folder it cannot create and with a file that is not JSON, the login item with a system that refuses and with one that already agrees, and the model. Neither is tried by hand in the app: that takes a configuration file that cannot be written and a system that refuses a login item. Which errors `SMAppService` throws, and when, was read in its header and not seen.

## Decided by the maintainer

Answers the maintainer gave to open questions of this phase. The provisional decisions are under "Provisional decisions" in [README.md](README.md#provisional-decisions).

| Question | Decision | State |
|---|---|---|
| Opening at login on a fresh install | [../decisions/login.md](../decisions/login.md) | Built, in the General pane only |
| The steps of first launch, and connecting with one click | [../decisions/introduction.md](../decisions/introduction.md), [../decisions/connecting.md](../decisions/connecting.md) | Built |
| `⌘Q` | [../decisions/quit.md](../decisions/quit.md) | Built in the main menu and in the context menu of phase 6, where only a click or return quits |
| The system's shortcuts while a shortcut is recorded | They are turned off only while the global shortcut is being recorded, and always turned back on, unless the only way to do it needs a permission of the system that raises a dialog. | Not built: [../decisions/recording.md](../decisions/recording.md) |
