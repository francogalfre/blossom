# Phase 7: command bar

## Goal

The user acts on agents from the keyboard, from any app.

## Scope

The command bar of [../design/panels.md](../design/panels.md), opened with the global shortcut.

Start after phases 2, 4 and 6. The global shortcut is shared with the Shortcuts pane of phase 5: whichever phase comes first builds it.

## Out of scope

Commands contributed by plugins, which are not specified. Commands that drive an agent beyond what the protocol carries.

## Tasks

### The global shortcut

- Layers: platform.
- Registers the shortcut system-wide, `⌥ Space` by default, without asking for accessibility permission if the system allows it. Reports a shortcut that is already taken.
- Done when: the shortcut opens the bar from any app and from a full screen app, and changing it in settings takes effect at once.

### The bar

- Layers: platform, presentation, theme.
- Opens from the notch and takes the keyboard, because the user asked for it. `esc` or clicking elsewhere closes it and returns focus to the app that had it.
- Done when: focus returns to the previous app in every way of closing; typing filters at once; arrow keys move the selection, which shows the accent border.

### Results

What the bar offers is a business rule, so the core produces it.

- Layers: application, bridge.
- For a query, the core returns results in three groups: pending requests first, then sessions, then Blossom's own actions (dismiss finished sessions, open settings, hide, quit). Running a result sends an intent.
- Done when: reducer or projection tests cover the grouping, the order and the filtering; answering a request from the bar has the same effect as answering it in the request panel.
