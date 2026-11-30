# Panels

A panel grows from the notch, centered on it, black, 380 wide with an 18 radius below. It is one shape with the notch.

## Frame

- **First strip:** as tall as the notch. A caption on the left in secondary; on the right the stack and the badge, as in the ear. The hardware hides the middle.
- **Content:** 10 top, 12 sides, 12 bottom, 12 between blocks. Lists use 6 by 8 padding and 8 between groups.
- **Footer:** see [components.md](components.md).

## Peek

Opens when the pointer rests on the ear. Caption: the number of sessions.

Sessions grouped by agent. Each group has a header and its rows. A row shows the status icon, the session, and at the trailing edge its time, its progress, or a state chip. A session that needs you or failed uses a two-line row, with the reason on the second line. The row that needs you has the raised fill. A session running subagents shows their number as a neutral chip before its trailing value, such as `3 subagents`.

Footer: "Opened by hovering the ear", then `↑↓` move and `↩` open.

## Request

Opens by itself when a request arrives. It never takes keyboard focus by itself. Caption: "Request 1 of N".

1. **Header:** the agent's tile at 28, "<agent> needs permission" at title size, and a "Needs you" state chip at the trailing edge.
2. **What it wants:** the agent's description in a code block, at the request code size.
3. **Answers:** one button per option the agent offered, in a row, each 32 tall with its keycap. "Allow once" is the primary button.

| Option | Key |
|---|---|
| Allow once | `A` |
| Always allow | `⇧A` |
| Reject | `D` |
| Always reject | `⇧D` |
| Next request | `Tab` |
| Later | `esc` |

With more requests pending, a 36 tall strip under a hairline shows the other agent's tile at 20, "<agent> is also waiting" in secondary, and the `Tab` keycap.

Footer: "Keys answer only after you hover or click", then `esc` later.

Later closes the panel and leaves the request pending; the badge stays amber and hovering the ear opens it again.

## Detail

Opens from a row in peek. Caption: a back chevron and "All sessions".

1. **Header:** the tile at 28, the session at title size, the agent and its status in secondary, the elapsed time at the trailing edge.
2. **Context:** neutral chips in Geist Mono, such as the folder and the branch.
3. **Steps:** rows 28 tall, each with a status icon, what happened, and its time. Finished steps are secondary; the current one is primary.
4. **Output:** the latest lines in a code block, the newest in primary.

Footer: "Opened from a row in peek", then `←` back and `⌫` dismiss.

Steps, context and output need data the protocol does not carry yet. Build the header first.

## Command

Opens with the global shortcut, so it may take the keyboard. 440 wide. Caption: "Command".

- **Input:** 40 tall, a search icon, text at title size, a hairline below.
- **Results:** grouped under tertiary captions. "Waiting for you" comes first, then "Sessions", then "Blossom".
- A result is a row: a tile or an icon, the action, and a keycap or a count at the trailing edge. The selected result has the raised fill and the accent border.

Footer: "Opened with the global shortcut", then `↑↓` move and `esc` close.

## First launch

There is no onboarding window. Blossom introduces itself from the notch, in three panels with the standard frame.

1. **Welcome, 1 of 3.** The mark at 44, "Blossom lives up here" at the welcome title size, three short sentences in secondary, and a primary button "Find my agents" with the `↩` keycap.
2. **Agents, 2 of 3.** One two-line row per known agent: tile, name, "Found on this Mac" or "Not installed", and a checkbox. Tiles appear in the first strip as agents are turned on. Footer: a link "Bring your own agent" and a primary "Continue".
3. **Keyboard, 3 of 3.** "Press" followed by the shortcut in large keycaps, one sentence explaining that Blossom never takes the keyboard by itself, and a row with the accent border and a ring: "Waiting for you to press it". Pressing the shortcut finishes. Footer: links "Use another shortcut" and "Skip".

Sound, haptics and opening at login are not asked here. They keep their defaults and live in settings.
