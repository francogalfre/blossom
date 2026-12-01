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

Done, except the row for `command`, which arrives with phase 7. The decision is [../decisions/modes.md](../decisions/modes.md) and the rules the table does not give are in [../product/notch.md](../product/notch.md) under Changing mode. What each mode carries across the bridge grows with its task: at first live had the agent, a toast its agent and badge, the request panel its request, and peek and detail nothing. The presentation layer changed too, because the request panel had to read from the mode: a mode without a view draws the ear until its task builds it. A request opens its panel by itself, as it did before and as the owner decided in [../decisions/opening.md](../decisions/opening.md); it raises no toast. The app reported no signal and no resting pointer then: the tasks below add both.

## Tasks

### Toast

- Layers: application, presentation, theme.
- One message when a session finishes, fails or needs you, held for the duration of the specification, one at a time and in order. A request raises no toast: its panel opens by itself, as the owner decided in [../decisions/opening.md](../decisions/opening.md).
- Plays the sound and the haptic of its kind when the preference allows, once phase 5 has stored it.
- Done when: the mock shows a done toast and then the request panel of its request; two events in a row queue instead of overlapping; a toast never takes focus.

Done. The words of a toast, its padding, its curve and the sounds are built choices in [../design/tokens.md](../design/tokens.md), and what it does next to a panel, to the pointer and to a request is in [../product/notch.md](../product/notch.md) under Toast. The ones that are product decisions are listed in [README.md](README.md) under "Decided while the owner was away". The second line was a fixed sentence until peek gave sessions a title and statuses a reason; it is one of those when the adapter sent it. A toast takes no key and no click: the window has no interactive region while one is shown. Not checked: the sounds and the tap, the one of approving a request included, which were kept off while the app ran on the owner's machine.

### Hidden

- Layers: application, bridge, platform.
- With the preference on, the notch draws nothing until a session needs you or fails. In a full screen app it hides with the menu bar and follows the same rule.
- Done when: a completed session does not bring the ear back, a request does, and leaving full screen restores the ear.

Done. The rule is in the core since the first task; this one adds the platform half: the app watches the presentation options of the system and reports a full screen app in front as a signal. Checked with reducer tests and, for "Hide until something needs you", on captures of the mock: nothing but the notch until the request, then its panel. Not checked: a real full screen app, which would have taken over the owner's screen. The hand check is in [../product/notch.md](../product/notch.md) under Hidden.

### Peek

- Layers: application, bridge, platform, presentation.
- Opens when the pointer rests on the ear, lists sessions grouped by agent, and closes after the pointer leaves, with the delays of the specification. The panel must accept the pointer without taking focus.
- Sessions need a title to list: the protocol carries none today. Add it following the recipe for a new message, in the same change.
- Done when: the mock's sessions appear grouped under their agents with the right status icon; moving through the menu bar does not open it by accident.

Done. The protocol gained two additions, the title of a session, as the update ACP calls `session_info_update`, and an optional reason on a status; the host also stamps the moment of each status, so a row can say how long its session has been working. The Claude Code adapter names a session after the folder it runs in. What the specification does not give is in [../product/notch.md](../product/notch.md) under Peek and in the built choices of [../design/tokens.md](../design/tokens.md). Checked with reducer tests, tests of the resting pointer and off-screen renders against the design. Not checked: anything with a real pointer or key. Hovering, the highlight of the row under the pointer, clicking a row and the arrows are left for the owner, with the script in the pull request.

### Context menu

- Layers: platform, presentation.
- Right-clicking the ear offers the four items of the specification. Dismiss sends the intent that already exists.
- Done when: every item works, and the menu is reachable by keyboard after an explicit interaction.

Done. The core also changed, though the task names two Swift layers: the menu is a form of panel there, see [../decisions/modes.md](../decisions/modes.md). Checked with reducer tests, model tests and off-screen renders against [../design/notch.md](../design/notch.md). Not checked: the right click, each item and the keys, which need a real pointer; the script is in the pull request.

### Live

Depends on phase 3: it needs an agent that reports what it is doing.

- Layers: protocol, application, bridge, presentation.
- The promoted session shows its activity and its elapsed time, or its progress when the agent reports one.
- Done when: with exactly one working session the ear shows it, and with two it returns to the stack.

Done, with the centered layout of [../decisions/centered.md](../decisions/centered.md): the notch grows to both sides. The protocol gained `activity_update`, an activity with an optional progress, and the mock reports both. Checked with reducer tests, a test of the translation, model tests and off-screen renders measured against [../design/notch.md](../design/notch.md): the tile left of the notch, the activity and the time or the progress and its ring on the right, both sides equally wide, a long activity truncated at a third of the space beside the notch. The two-sided layout was built from the text, as nothing draws it; what the text does not give is in the built choices of [../design/tokens.md](../design/tokens.md). Not checked: the motion between live and the other modes, which needs eyes on a running app.

### Detail

Depends on phase 3 for steps and output.

- Layers: application, bridge, presentation.
- Opens from a row in peek. Build the header first: tile, session, agent, status and time. Steps, context and output follow when the protocol carries them.
- Done when: opening a session shows its header, back returns to peek, and dismiss removes a finished session.

Done as far as the protocol goes: the header, the reason of a session that waits or failed, back and dismiss. Context, steps and output wait for messages the protocol does not have: [detail.md](detail.md) specifies them, with the number of subagents peek is missing, and lists what the owner has to decide first. Checked with reducer tests and off-screen renders. Not checked: the click on a row, the keys and the click on back, which need a real pointer.
