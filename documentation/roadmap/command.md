# Phase 7: command bar

## Goal

The user acts on agents from the keyboard, from any app.

## Scope

The command bar of [../design/panels.md](../design/panels.md), opened with the global shortcut.

Start after phases 2, 4 and 6. The global shortcut is shared with the Shortcuts pane of phase 5, which came first and built half of it: the shortcut is a preference of the core, recorded in settings and refused when the system's own shortcuts use it. Registering it is left for this phase.

## Out of scope

Commands contributed by plugins, which are not specified. Commands that drive an agent beyond what the protocol carries.

## Tasks

### The global shortcut

- Layers: platform.
- Registers the shortcut of the preferences system-wide, `⌥ Space` by default, without asking for accessibility permission if the system allows it. Reports a shortcut that is already taken by another app; the recorder of the platform layer already refuses the system's own. The preference stores the name of the key, not its code: registering needs the code, so either look it up from the name or store it too, in the same change. The core accepts any shortcut it is sent: that one needs `⌘`, `⌃` or `⌥` is a rule of the recorder alone, so decide here whether the core should hold it before a hand-edited file registers a bare key. If the code is stored next to the name, write and read both together: a save keeps every key it does not know inside the shortcut, so an older version would leave the code of the previous key beside a new name.
- Done when: the shortcut opens the bar from any app and from a full screen app, and changing it in settings takes effect at once.
- Built: `GlobalShortcut` and `CarbonShortcutRegistrar` in the platform layer, and `can_be_global` in the core; see [../decisions/registration.md](../decisions/registration.md). Pressing the shortcut was not seen and is left for the owner, with a script in the pull request.

### The bar

- Layers: platform, presentation, theme.
- Opens from the notch and takes the keyboard, because the user asked for it. `esc` or clicking elsewhere closes it and returns focus to the app that had it.
- Done when: focus returns to the previous app in every way of closing; typing filters at once; arrow keys move the selection, which shows the accent border.
- Built: `CommandBarView` and its query field in `apps/macos/sources/presentation/command`, and `KeyboardHold` in the platform layer, see [../decisions/keys.md](../decisions/keys.md). What needs a real keyboard was not seen and is left for the owner, with a script in the pull request.

### Results

What the bar offers is a business rule, so the core produces it.

- Layers: application, bridge.
- For a query, the core returns results in three groups: pending requests first, then sessions, then Blossom's own actions (dismiss finished sessions, open settings, hide, quit). Running a result sends an intent. Phase 9 adds a group per plugin after the requests, see [plugins.md](plugins.md).
- Done when: reducer or projection tests cover the grouping, the order and the filtering; answering a request from the bar has the same effect as answering it in the request panel.
- Built: `CommandBar` in `crates/application/src/mode/command`, the intents of the bar and their arms in the reducer, and the records of the bridge. What it lists and does is under Command in [../product/notch.md](../product/notch.md).
