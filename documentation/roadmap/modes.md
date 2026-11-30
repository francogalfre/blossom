# Phase 6: remaining modes

## Goal

The notch moves through every mode of [../product/notch.md](../product/notch.md).

## Scope

Live, toast, hidden, peek, detail and the context menu, as drawn in [../design/notch.md](../design/notch.md) and [../design/panels.md](../design/panels.md).

Start after phases 2 and 4. Each task below is independent unless it says otherwise.

## Out of scope

The command bar (phase 7). The request panel (phase 2).

## Which mode the notch is in

The core decides, never the app. The table "Changing mode" in the product specification is a business rule: it belongs in the application layer, as a projection of the state, with reducer tests. Time enters the reducer as events, so the reducer stays pure; the app only reports that a duration from the theme has elapsed.

Whether the request panel is open or was put off, and which pending request it shows, move into the core with this task and not before. Until then the presentation model holds them, as [requests.md](requests.md) says. This is decided: they do not move earlier.

Build this first. Every task below depends on it.

- Layers: application, bridge.
- Done when: reducer tests cover every row of the table, and the bridge exposes the current mode with what that mode needs to render.

## Tasks

### Toast

- Layers: application, presentation, theme.
- One message when a session finishes, fails or needs you, held for the duration of the specification, one at a time and in order. The toast for "needs you" does not leave: it opens the request.
- Plays the sound and the haptic of its kind when the preference allows, once phase 5 has stored it.
- Done when: the mock shows a done toast and then a needs-you toast that becomes the request; two events in a row queue instead of overlapping; a toast never takes focus.

### Hidden

- Layers: application, platform.
- With the preference on, the notch draws nothing until a session needs you or fails. In a full screen app it hides with the menu bar and follows the same rule.
- Done when: a completed session does not bring the ear back, a request does, and leaving full screen restores the ear.

### Peek

- Layers: application, bridge, platform, presentation.
- Opens when the pointer rests on the ear, lists sessions grouped by agent, and closes after the pointer leaves, with the delays of the specification. The panel must accept the pointer without taking focus.
- Sessions need a title to list: the protocol carries none today. Add it following the recipe for a new message, in the same change.
- Done when: the mock's sessions appear grouped under their agents with the right status icon; moving through the menu bar does not open it by accident.

### Context menu

- Layers: platform, presentation.
- Right-clicking the ear offers the four items of the specification. Dismiss sends the intent that already exists.
- Done when: every item works, and the menu is reachable by keyboard after an explicit interaction.

### Live

Depends on phase 3: it needs an agent that reports what it is doing.

- Layers: protocol, application, bridge, presentation.
- The promoted session shows its activity and its elapsed time, or its progress when the agent reports one.
- Done when: with exactly one working session the ear shows it, and with two it returns to the stack.

### Detail

Depends on phase 3 for steps and output.

- Layers: application, bridge, presentation.
- Opens from a row in peek. Build the header first: tile, session, agent, status and time. Steps, context and output follow when the protocol carries them.
- Done when: opening a session shows its header, back returns to peek, and dismiss removes a finished session.
