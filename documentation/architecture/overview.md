# Architecture

## Layers

```
presentation ─┐
              ├─▶ application ─▶ domain
infrastructure┘
```

Dependencies point inward only. Each layer is its own Rust crate or Swift target, so an import in the wrong direction does not compile.

| Layer | Where | Role |
|---|---|---|
| domain | `crates/domain` | Agents, sessions, requests, priority, logos. Pure types and rules. Depends on nothing. |
| application | `crates/application` | The notch state, the reducer, the use cases and the ports. |
| infrastructure | `crates/infrastructure` | Implements the ports: adapter processes, the packages of adapters, Extism plugins, the configuration file. |
| protocol | `crates/protocol` | Wire contracts shared with adapters and plugins. Types only, and no behavior beyond how they are read: a logo it cannot read is read as no logo. |
| bridge | `crates/bridge` | UniFFI facade: start the core, subscribe to state, send an intent. |
| presentation | `apps/macos/sources/presentation` | SwiftUI views and the theme. Renders, never decides. |
| platform | `apps/macos/sources/platform` | AppKit and system APIs. Knows nothing about agents. |
| application (Swift) | `apps/macos/sources/application` | Entry point and composition root of the app. |

Business rules live in the Rust core. The Swift app renders what it receives and sends intents back. Windows and Linux will bring their own interface on top of the same core, so nothing in `crates/` depends on Apple frameworks.

A rule of thumb for any new line of code: if another platform would need the same rule, it belongs in the core.

## The core

### State and reducer

`NotchState` in `crates/application` is the single source of truth. It changes in exactly one place: `reduce(state, event) -> state`, a pure function with no I/O and no clock. Everything that can happen is an `Event`. A user `Intent` enters the reducer wrapped in an event, so there is one path for every change. So does a `Signal`: what the app observed and the user did not ask for, such as a toast that was held for its duration. The state holds each session behind a shared pointer, so the state before an event, which the running notch keeps to compare, shares with the state after it every session the event did not change.

After every event the reducer settles the state: a toast that stopped being true leaves the queue, and a panel whose subject is gone closes or falls back. See [../decisions/modes.md](../decisions/modes.md).

### Projections

Views do not receive the whole state. The application projects it into a shape made for rendering. `Ear` is the projection for idle mode: which tiles to show, how many agents did not fit, and the highest priority. The rule "three tiles, then `+N`" lives there, not in Swift. `PendingRequest` is the projection of a request that waits for an answer: the agent that asked, and the permission with what it wants to do and the options it offered, or the question with its options.

`Mode` is the projection that says what the notch shows: hidden, idle, live, a toast or a panel, each with what it needs to render. Peek, for one, carries its sessions already grouped by agent and ordered, each row with its title, its branch, its state, its reason, the moment its status began, its progress, how many subagents it runs while it works, and the stages of a run with the one it is at, and which row is selected: the selection is part of the state and moves with intents. Detail carries the same row for one session, its agent, whether it can be dismissed, its web address, its context, the steps of its turn with when each began and ended, and the last lines of its output. The introduction of first launch is a panel too, with its step, and so is the panel of a plugin, with what the plugin answered; see [plugins.md](plugins.md). The context menu of the ear is a panel form too, with the number of sessions it would dismiss and whether hiding is on. The command bar is a mode of its own: the query, and its results in their groups, each with the command it runs and whether it is selected; the state holds the query and the selected command as the form of the open panel. Live carries the agent of the working session that has worked longest, a session of an agent before a run, how many other sessions work, what it is doing, or else its title, its progress when it reported one, and the moment it started working. The table "Changing mode" of [../product/notch.md](../product/notch.md) lives there and in the reducer, not in Swift. The state holds what it follows from: the toasts that wait, which form of panel is open and whether it opened by itself, and which pending request the request panel shows.

### The running notch

`Notch` owns the state behind a lock. `Notch::start` loads the configuration, puts its preferences and its adapters in the state and launches every adapter that is on; each adapter pushes events into the notch from its own thread. `subscribe` registers an observer, which is called with the current state as soon as the thread that notifies gets to it, and after every change; a new observer also gives the others the current state again. Observers run after the state is released and after the thread that changed it did what the change asked of the hosts, one notification at a time and in order: a thread that changes the state while another thread is notifying leaves the newest state for that thread to deliver and goes on. The thread that notifies is whichever changed the state first, an adapter's or the one of the app that sent an intent. So a slow observer holds only the thread that notifies, never the state, and an observer may send an intent back into the notch; an observer that falls behind sees the newest state, not every one between.

`send` passes an intent through the reducer, the same way the events of an adapter go.

Plugins follow the same shape. The plugin host reports what it found in its folder and how each module described itself, and each report is an event. After every event a pure function, `tasks`, says what the host must do because of it, such as installing a file the user picked, removing a plugin, or asking one for its indicator because peek opened; the notch hands those tasks to the host after releasing the lock. The host never reports on the thread that gave it a task. The settings of the plugins are saved like the preferences, when an event left them different. See [plugins.md](plugins.md).

The preferences are part of the state and change only through the `ChangePreference` intent. After an event that left them different, and before the observers are called, the notch tells the configuration store to save them. The write happens while the state is locked, so two changes are stored in the order they were made. See [../decisions/preferences.md](../decisions/preferences.md).

A request that entered the notch state, or that an event raised, is never dropped silently. After every event, wherever it came from, a pure function next to the reducer, `outcomes`, compares the requests that were pending before, the event, and the state after it. Each request that was pending or that the event raised, and is not pending any more, gets one outcome: the selected option when an intent resolved it, cancelled in every other case, such as a closed session, or a request for a session the notch does not know. The notch derives the outcomes while the state is locked and tells the adapter host to answer each one after releasing the lock, so nothing is written to an adapter while the state is held.

When an adapter goes away, because its output ended or because the host dropped it, the adapter host forgets where its requests came from and then raises an event that withdraws each one that was still pending, so the notch drops them. A withdrawn request gets the cancelled outcome like any other, and the adapter host ignores it because it already forgot that request: nothing is written. The adapter host then reports that the adapter stopped, and why. Its sessions stay as they were until the user starts it again, turns it off or removes it.

An adapter also withdraws a request itself, with `$/cancel_request`, when the user answered it somewhere else. The adapter host looks up the pending request that this adapter sent with that identifier and raises the same event. This time it still remembers where the request came from, so the cancelled outcome is written back. A cancellation that names no pending request of that adapter raises nothing, so an adapter cannot withdraw the request of another.

The adapters are part of the state too: each with its source, a package or a command, and whether it is off, starting, running or stopped with a reason. The adapter host reports a manifest, which adapter a session belongs to and a stop as events, and hands over everything one message of an adapter becomes at once, so nothing else is reduced between a session and the adapter that claimed it; turning one on or off, adding, removing and starting one again are intents. A session belongs to the adapter that claimed it, and leaves the state when that adapter is turned off, removed or started again. Each adapter names its sessions and agents in a namespace of its own: before the reducer sees an event of an adapter, the notch writes the identifiers in it as `<adapter>/<identifier>` and drops an event that names another adapter or that an adapter never reports, such as an intent, so two adapters can use the same identifiers and an adapter reaches only its own sessions and agents. After every event another pure function, `launches`, compares the adapters before and after and says which to start and which to end, and the notch tells the adapter host once the state is released. A launch that fails becomes a stopped adapter, so the core starts with whatever does start. Each launch has a number: the adapter host is told to end a launch by it, and an event of a launch that is no longer the current one of its adapter is dropped before the reducer sees it, so nothing a process says after it was ended reaches the state. When the list of adapters or a switch changed, the notch tells the configuration store to save the list, like the preferences. `AdapterSummary` is the projection for a list of adapters: a name, the package or the command as one line, the identity of its first agent, and what it is doing. See [../decisions/lifecycle.md](../decisions/lifecycle.md).

The limits of a plan follow the same shape. An agent that offers them is kept in the state with the windows it last read; after every event, `limit_reads` says which agents to ask with `limits/read`, and `next_alarm` the moment of the next read, which the adapter host rings as a signal with its own clock. The rules of when to ask, the normalization of a window and the toast at a threshold are in `crates/application/src/limits`; see [../roadmap/limits.md](../roadmap/limits.md).

A write of the configuration that fails does not undo the change. The store reports it, the notch reduces an event that says which part is behind, the preferences, the adapters or the settings of the plugins, and the snapshot tells the settings window that something is. The next change writes again the part that is behind, with its own; a part stops being behind when its write succeeds.

### Ports

The application declares what it needs as traits in `crates/application/src/ports`: an adapter host, the packages of adapters, a plugin host, a configuration store, a catalog source and `Connections`. Infrastructure implements them. The application never names an implementation.

`Connections` has two operations, start and perform, like the catalog source. Started, it looks for the agents Blossom includes an adapter for and reports, per agent, whether it is installed and whether its hooks are in place; performing a task, it connects an agent, disconnects one or lists the repositories of GitHub Actions, and reports how that ended. The core decides when: an intent of the user, continue on the agents step of the introduction or an action of the Agents pane, puts the agent in the work of the state, and a pure function, `connection_tasks`, turns what changed into tasks. Only once a connection succeeds does the reducer add the adapter, as a `package` entry with the identifier of the agent, or turn it on again. `HookConnections` implements it, on one thread of its own that takes the tasks in order. It reads, from the same `AdapterPackages` the adapter host launches packages with, the program of each tool, which it looks for, and the hook templates with the file each one goes into, see [adapters.md](adapters.md). What is written and how is in [../decisions/connecting.md](../decisions/connecting.md).

### Concurrency

The core has no async runtime. The adapter host uses three operating system threads per launch of an adapter: one reads its output, one writes to its input, so that a write never waits for the adapter to read; a write that would leave more than 4 MiB unread closes the input instead, and the thread that wrote it ends the adapter, and one waits for its process to exit and ends its group. It starts one more, for two seconds at most, to kill a launch that was ended and did not leave. `shut_down`, which the app calls when it quits, ends every launch the same way at once and waits for them on the thread that calls it. Add a runtime only when blocking threads stop being enough, and record that decision.

The core writes to the standard input of adapters, and a write to an adapter that just exited raises `SIGPIPE`, which terminates a process by default. A Rust program ignores that signal at startup, but the core is a static library inside a native app and gets no such startup. So an app that embeds the core ignores `SIGPIPE`, where the system has it, before it starts the core; the macOS app does it first thing in `main.swift`. The write then fails with an error, which the adapter host ignores. Adapters still start with the default behavior: the standard library restores it in the processes it spawns. Ignoring the signal stays in each app. This is decided, and it is reconsidered when a second app exists.

## The bridge

`crates/bridge` exposes one object, `Core`, with five operations: start, with the path of the configuration file, the folder of the app and the home folder Blossom reads and writes the files of the agents in, subscribe, send an intent, report a signal and shut down, which ends the adapters when the app quits. Beside it, one function, `self_test`, checks a built app for `Blossom --selftest`: it starts a `Core` in a temporary folder and returns a list of `SelfTestFailure`, empty when the app is whole; see [pipeline.md](pipeline.md#checking-a-built-app). It owns the Rust composition root and defines its own FFI records; application and domain types never cross the boundary directly. Mapping from application types to FFI records happens in the bridge. An observer receives a `Snapshot`: the projections of one state, the mode and the ear, the latest cue, the latest tap, the preferences, the adapters with their origin, whether a part of the configuration could not be saved, and the plugins with the file that could not be added and the round of their indicators, the included agents that can be connected and the repositories `gh` listed, delivered together. The request panel reads its request from the mode. The core calls its observers after every event, also one that changed nothing; the stream of the Swift wrapper leaves out a snapshot equal to the last one it streamed.

`bun run generate` produces the Swift bindings from this crate. See [pipeline.md](pipeline.md).

## The macOS app

Four targets, declared in `apps/macos/project.yml`:

| Target | Sources | May import |
|---|---|---|
| `Bridge` | `sources/bridge` and the generated bindings | the core xcframework |
| `Presentation` | `sources/presentation` | `Bridge` |
| `Platform` | `sources/platform` | system frameworks, and Sparkle |
| `Blossom` | `sources/application`, `resources` | all of the above |

- `Bridge` adds what the generated bindings lack. Today that is an `AsyncStream` of snapshots over the callback interface.
- `Presentation` holds an observable model, the views of each notch mode, reusable components and the theme. It also turns the path data of a logo into the shape a tile fills, once for each path data it is given, since reading one takes up to half a millisecond and a tile is evaluated again whenever the view around it is, and looks a logo that is only named up in the catalog the app bundles: the core decides whether path data is a logo, and drawing it is the app's. The model keeps what the snapshot said, the mode and the ear, and nothing of its own: the next request, later and the pointer that engaged leave it as intents. The view of a toast holds it for the time the core gave it and the model reports that as a signal. The model also remembers the number of the last cue it played, so a cue that several snapshots carry is played once. The shell holds the cue it played for a duration of the theme and the model reports the end of that hold as a signal too.
- `Presentation` also holds the settings: a second observable model that keeps the preferences the snapshot said, which pane is shown and whether a shortcut is being recorded, was refused or is taken by another app, and the views of the window. It also keeps the adapters the snapshot said, for the Agents pane, and the command the user is typing to add one; turning an adapter on or off, adding, removing and starting one again leave it as intents. The plugins the snapshot said are kept the same way, for the Plugins pane, and every change to them leaves as an intent.
- `Platform` holds the non-activating panel, the measurement of the notch, and the rule for when the pointer gives the panel the mouse and the keys. See [../decisions/keys.md](../decisions/keys.md). It holds the recorder of a shortcut too: while it records, it takes the next key pressed in the settings window with `⌘`, `⌃` or `⌥`, refuses one that the system's own shortcuts already use, and stops on `esc` or when the window loses the keyboard. What a key press becomes is a pure value with tests. The notch panel hands every key it lets through to the model first, as a `PressedKey` that carries the characters typed, the letter of the user's Latin layout and the place of the key in the row of digits; the `keys` module of `blossom-application` decides which option, if any, it answers. It registers the command shortcut with the system, through `GlobalShortcut` and a registrar the composition root chooses, and finds the code of its key from the name on the current keyboard layout; see [../decisions/registration.md](../decisions/registration.md). It also holds the settings window, a standard window that takes the keyboard because the user opens it and gives it back to the app that had it when it closes, and the main menu, whose `⌘,` opens it. While that window is open Blossom is the active app, which it never is otherwise, so the window asks for mouse-moved events: the notch panel watches the pointer through a local monitor then, and would see nothing without them.
- `Platform` also holds the rule for a pointer that rests: `PointerRest`, a second pure value type next to `PointerEngagement`, says when the pointer has stayed engaged for the hover delay and when it has stayed outside for the leave delay. The panel tells the composition root each change of the pointer, engaged, rested, left or a secondary press inside the region, and the model sends it to the core as an intent.
- `Platform` also reads a swipe of two fingers on the ear: `PointerSwipe`, a pure value type, fixes the axis of a gesture and says once whether it went down or up, and the panel reports it to the composition root, which sends `OpenPeek` or `ClosePeek`.
- `Platform` also holds the keyboard for the command bar: `KeyboardHold`, a third pure value type, says when a region the user asked for with the shortcut keeps the keyboard without the pointer. When the hold is lost the panel tells the composition root, and the model closes the bar.
- `Platform` also says whether the app in front is in full screen, from the presentation options the system publishes. The composition root reads it again each time those options change and reports it to the core as a signal, so a change that is published while another is being handled is not lost. `ScreenFilling` says whether the app in front has a window that covers a whole display, from the window list once a second; the composition root starts it only while both full screen preferences are on and the notch can be seen, and reports a change as a second signal. The core decides whether either hides the notch.
- `Platform` also follows the screens. `ScreenChanges` waits for the notices of one change of screens to settle before the composition root places the notch again. `ScreenVisibility` says whether the window can be seen now, as `canBeSeen`: not while the Mac or its displays sleep, another session is in front, the screen is locked or the window is covered whole. The composition root passes it to the panel, which then stops watching the pointer, and places the notch again when it can be seen. It is the one value a loop of the views follows to pause.
- `Platform` also holds the updates. `ApplicationPlace` reads where the app runs from: whether it was translocated, whether its volume is read only and whether its folder can be written. The composition root reports that once at launch, with whether the build is a release and the key of Sparkle in its `Info.plist`, as the signal `UpdateConditionsReported`; the `updates` module of `blossom-application` decides whether updates are allowed, and the snapshot says so. `Updater`, the one type that imports Sparkle, starts it only once the snapshot allows updates and follows the preference of automatic checks; see [../roadmap/distribution.md](../roadmap/distribution.md#updates).
- The login item of `Platform` remembers whether the system refused its last request. The composition root passes that to the settings model after every snapshot, and the General pane says so.
- `Platform` shows a file in Finder, or the nearest folder that exists when the file does not. The Agents pane uses it for the configuration file, through a closure of the composition root. It also opens the panel of the system to pick one `.wasm` file, which the Plugins pane uses to add a plugin.
- The main menu of `Platform` also holds "Quit Blossom", which is off while the composition root says it may not quit: it may only while Blossom is the active app and the notch panel does not have the keyboard. See [../decisions/quit.md](../decisions/quit.md).
- `Platform` also plays a sound by name and a trackpad tap. Which sound goes with which cue is a theme token, and the composition root puts the two together.
- `Blossom` creates the core, the models, the views, the windows and the menu, and connects them. Nothing else does. It also applies the preferences that the system or a window must be told, each time a snapshot brings them: the scheme becomes the appearance of the settings window, and without one the window follows the system; the screen decides which display the notch is measured on; and a change of opening at login is passed to the login item of the platform layer, which registers the app with the system or takes it out. The first value a launch brings is not a change, so starting Blossom never touches the login items, except in a release build: see [../decisions/login.md](../decisions/login.md).

## Data flow

1. The app starts the core with the path of the configuration file and the folder of the app.
2. The core launches every adapter listed there that is on, a package of the app or of the catalog through the runtime the app brings, or a command as it is written, and sends `initialize`.
3. Each adapter answers with its manifest, which makes it running, and then reports sessions.
4. Infrastructure translates wire messages into application events.
5. The reducer produces the next state; observers are called with it.
6. The bridge projects the state into a snapshot of FFI records; the Swift wrapper exposes the snapshots as an `AsyncStream`.
7. The composition root hands each snapshot to the notch model and its preferences and adapters to the settings model, and the views render them.
8. The views report the frame the pointer can act on, the ear, the shape of live or the whole panel, which request it shows and whether the panel opened without a click inside it. The composition root passes them to the panel, which watches the pointer inside that frame and tells the model when the user engages. The model sends that as an intent, and the core decides what it opens.
9. A view sends an intent through a closure the composition root injected into its model. A control of the settings window sends `ChangePreference` and draws nothing new by itself: it shows the preference again when the next snapshot says so. Before the model sends an answer it asks the panel, through another injected closure, whether answers are paused. The intent travels through `Core.send(intent:)` into the reducer. Whenever a request stops being pending, the adapter host writes its outcome to the adapter that asked, unless that adapter is gone.

## Composition roots

- Rust: `crates/bridge/src/core.rs` picks the infrastructure implementations.
- Swift: `apps/macos/sources/application/composition.swift` wires core, model, views and window.

## Integrations

- **External adapters** are separate processes. See [protocol.md](protocol.md), and [adapters.md](adapters.md) for the packages the app includes.
- **WASM plugins** run in process, in a sandbox. See [plugins.md](plugins.md).

## Configuration

The core reads one JSON file, and writes it. Its path is `~/Library/Application Support/Blossom/configuration.json`, or the value of `BLOSSOM_CONFIGURATION`. A missing file means no adapters and every preference at its default, and a first launch: the core starts the introduction and writes the file at once with the defaults, see [../decisions/introduction.md](../decisions/introduction.md).

```json
{
  "adapters": [
    { "package": "claude", "enabled": true },
    { "command": "bun", "arguments": ["run", "source/main.ts"], "enabled": true }
  ],
  "preferences": {
    "opensAtLogin": false,
    "screen": "builtIn",
    "hidesInFullScreen": true,
    "countsAppsThatFillTheScreen": false,
    "hidesUntilNeeded": false,
    "scheme": "system",
    "accent": "bloom",
    "playsNeedsYouSound": true,
    "playsFailedSound": true,
    "playsDoneSound": false,
    "playsHaptics": true,
    "doneThreshold": 0,
    "limitThreshold": 0,
    "asksCommandLinesForLimits": false,
    "commandShortcut": { "key": "Space", "command": false, "control": false, "option": true, "shift": false },
    "checksForUpdates": false
  },
  "plugins": { "tally": { "enabled": true, "grants": { "network": [], "files": [] } } }
}
```

An adapter is a `package`, an adapter the app includes or the catalog installed, named by its identifier; or a `command` of the user's own. Packages and how the core finds and checks one are in [adapters.md](adapters.md). Connecting an included agent writes its `package` entry, with the repositories to watch as the `arguments` of `actions`. Adapters start in the folder that contains the file, so commands may be relative to it. `arguments` and `enabled` are optional: the arguments follow the command or the package, and an adapter the file does not turn off is on. Plugins live in the folder `plugins` next to the file, and `plugins` in the file says which ones are on and what each was granted; a plugin it does not name is off and was granted nothing. See [plugins.md](plugins.md). While the introduction of a first launch has not ended, `introduction` holds its step, `welcome`, `agents` or `keyboard`, and the next launch shows it again there; the core removes the key when the introduction ends.

Every preference is optional, and so is `preferences`: what the file does not say keeps the default of [../design/settings.md](../design/settings.md), shown above. `screen` is `builtIn` or `main`, `scheme` is `system`, `light` or `dark`, `accent` is `bloom`, `violet`, `sky` or `graphite`, and `doneThreshold` is the least time a session works before its toast of done is raised, in seconds: `0`, `30`, `60`, `120` or `300`. `limitThreshold` is the share of a plan limit that raises its toast, in percent: `0`, off, `50`, `75`, `90` or `95`. A value outside those makes the file invalid. `asksCommandLinesForLimits` lets the core ask an agent whose limits need its command line, see [../roadmap/limits.md](../roadmap/limits.md). `commandShortcut` is a key and the modifiers held with it; a modifier it does not name is not held. The `key` is the name the platform that recorded it gives the key, such as `Space`, `K` or `F5` on macOS, and the core does not interpret it. The core only says whether a shortcut can be global, which takes `⌘`, `⌃` or `⌥`.

The core writes the file when it starts without one, when a preference changes, when the list of adapters or one of their switches changes, and when the settings of a plugin change, and only then. For a preference it sets the preferences it knows and keeps every other key, also the ones it does not know, and it leaves `adapters` as the file has it. For the adapters it writes the list of the state over the one of the file: an adapter whose command and arguments stay the same keeps its other keys, and one added to the file by hand while Blossom runs is lost. It creates the file and its folder when they are missing. The app never writes it.

What belongs to the Mac and not to the user is kept apart, in `state.json` next to the configuration file, in the folder that holds the path the app was given, not the one a link leads to. Today it holds `catalog`: the highest sequence of a catalog index Blossom accepted, its digest, the revocations it lists and the digests of the packages installed from it. The core reads it at start, also when the configuration file is missing. When `state.json` does not hold `catalog`, the core takes the `catalog` of the configuration, or an empty record, writes it into `state.json` at that start, and then takes it out of the configuration; after that it writes the record only when the catalog changes. A `catalog` in the configuration is never read while `state.json` holds one, so a configuration brought from another Mac cannot lower or raise the trust of this one. A build from before `state.json` reads no record and starts from none, so going back to one loses the trust this Mac had built until the catalog is read again. The rest of the split, and how to keep the configuration in a repository of dotfiles, are in [../roadmap/dotfiles.md](../roadmap/dotfiles.md).

An app launched from Finder does not inherit the shell `PATH`. So the adapter host starts every adapter with the inherited `PATH` followed by a fixed list of folders where developer tools are installed, such as `~/.bun/bin`, and the system finds the command there. A command with a slash is a path: absolute as it is, relative to the folder of the file. The list and why it is a list are in [../decisions/commands.md](../decisions/commands.md). A package needs none of it to start, since the runtime is named by its path inside the app, and its adapter gets the same `PATH` for the programs it runs, such as `gh`.

## Recipes

How the common changes cross the layers. Each one is a single change set, documentation included.

### A new message in the adapter protocol

1. Add the type to `crates/protocol` and to the union of messages it belongs to.
2. Translate it into an event in the adapter host of `crates/infrastructure`.
3. Mirror the type in `sdks/adapter/source/protocol` and expose a method on the host interface.
4. Make the mock adapter send it.
5. Describe it in [protocol.md](protocol.md). A breaking change bumps the protocol version.

### A new thing the notch can know or do

1. Add the entity or value object to `crates/domain` if the concept is new.
2. Add the event, or the intent, to `crates/application` and handle it in the reducer. Add a reducer test.
3. Extend the projection that the views need.
4. Add the field to the FFI records in `crates/bridge` and map it.
5. Run `bun run generate`, then render it in `presentation`.

### A new visual value

Add the token to the matching file in `apps/macos/sources/presentation/theme/`, then use it from the view. Never the other way around.

### A new capability from the outside world

Declare a port in `crates/application/src/ports`, implement it in `crates/infrastructure`, and choose the implementation in the Rust composition root.
