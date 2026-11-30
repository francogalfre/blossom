# The notch

How Blossom behaves. This is the product specification. The rules that always hold are in [design.md](design.md), and how each mode looks is in [../design/](../design/README.md).

## Modes

| Mode | What the user sees | Status |
|---|---|---|
| `hidden` | Nothing, not even the ear. | specified, not built |
| `idle` | The hardware notch, plus the ear when agents are running. | built, see below |
| `live` | Ongoing activity of a session shown in the notch. | specified, not built |
| `toast` | A short message that appears and leaves by itself. | specified, not built |
| `panel` | A surface below the notch, in three forms: peek, request and detail. | specified, not built |
| `command` | A command bar. | specified, not built |

Every mode is specified below. Build what is written; where something is missing, ask the owner instead of inventing it.

## Changing mode

| From | To | When |
|---|---|---|
| idle | live | Exactly one session is working. With several, the ear keeps the stack. |
| any | toast | A session finishes, fails or needs you. One toast at a time, in order. |
| toast | idle or live | After four seconds. |
| toast, needs you | request | At once. That toast does not leave; it becomes the request panel. |
| idle or live | peek | The pointer rests on the ear. |
| peek | detail | The user opens a session row. |
| any | command | The global shortcut. |
| any | hidden | The user turned on "Hide until something needs you", or a full screen app is in front and "Hide in full screen apps" is on. |

## Idle

- **Nothing running.** The notch looks exactly like the hardware. On a Mac with a notch Blossom is invisible.
- **Agents running.** One ear grows to the right of the notch. There is never an ear on the left.
- **Tiles.** The ear shows one tile per agent that has at least one session, in the order the agents were announced. Three tiles at most; the rest collapse into `+N`.
- **Tile content.** The agent's logo, as a one-color mark on its identity color. Without a logo, its initials. Logos are not part of the protocol yet, so every tile shows initials; phase 12 of the roadmap adds them.
- **Badge.** One small badge shows the most urgent state among everything tracked: amber when an agent needs you, red when one failed, green when one is done. No badge when everything is simply working.
- **Order of urgency.** Needs you, then failed, then done.

Built so far: the ear, its tiles, `+N`, the badge, and following the screen when displays change. Not built: logos.

## Live

One session is promoted into the ear: what the agent is doing and for how long. When the agent reports a measurable step, its progress replaces the clock.

## Toast

The notch drops one message, holds it for four seconds and takes it back. It never takes focus. The toast for "needs you" says so and opens the request when the pointer reaches it.

## Sessions

- **Working.** The agent is doing something. No badge.
- **Done.** The agent finished what it was asked and it is the user's turn. For an agent that works in turns, the end of each turn is done. A new prompt makes the session working again.
- **Needs you.** The agent stopped to ask: a permission, a question, or anything it cannot continue without.
- **Failed.** The agent stopped on an error.

A session that is done or failed stays in the ear, with its badge, until the user dismisses it. Dismissing is available from the context menu, the command bar and the detail panel. A dismissed session comes back if it starts working again.

A session the user closes in the agent's own interface leaves the ear at once: there is nothing left to act on.

## Subagents

An agent may start helpers of its own. A subagent is never a session and never a tile. It belongs to the session that started it:

- while a subagent works, its session is working;
- a request from a subagent is a request of its session, and says which subagent asks;
- peek shows how many subagents a session is running.

## Hidden

A setting, off by default. While hidden, Blossom draws nothing even with agents working. A session that needs you or fails brings the ear back; one that completes does not.

In a full screen app Blossom hides with the menu bar and follows the same rule. That setting is on by default.

## Peek

Opens when the pointer rests on the ear, after a short delay so it does not trigger on the way to the menu bar. It lists every session grouped by agent. It closes shortly after the pointer leaves.

## Detail

Opens from a session in peek. It shows that session: its status, its steps and its latest output. Steps and output need data the protocol does not carry yet.

## Command

A command bar opened with a global shortcut, `⌥ Space` by default. It is the one shortcut the user can change. Because the user asked for it, it may take the keyboard. Pending requests come first in its results.

## Context menu

Right-clicking the ear offers Settings, Dismiss finished sessions, Hide until something needs you, and Quit Blossom. With the command bar, it is the only way into settings and out of the app: Blossom has no Dock icon and no menu bar item.

## First launch

There is no onboarding window. Blossom introduces itself from the notch in three steps: what it is, which agents to turn on, and the shortcut, which the user learns by pressing it. Sound, haptics and opening at login are not asked; they keep their defaults.

## Screens

- Blossom lives on the built-in display when it has a notch. A setting, "Show on", lets the user choose the main display instead.
- On a screen without a notch it draws a virtual notch centered at the top, so the behavior is the same everywhere.
- The notch is measured, never assumed: `NSScreen.safeAreaInsets` gives its height and the auxiliary top areas give its width.
- The notch is measured again whenever the screen configuration changes: a display connected or removed, a resolution change, the lid closing. The panel moves without a restart.

## Focus

A panel that opens by itself never takes keyboard focus. The user is typing somewhere else, and a stolen keystroke could approve something.

- The window is an `NSPanel` with `.nonactivatingPanel` that cannot become key or main.
- Single-letter shortcuts work only after an explicit interaction: a hover, a click or a global shortcut.
- Nothing destructive or irreversible is one accidental keystroke away.

## Requests

An agent may stop and ask. There are two kinds.

- **Permission.** The agent wants to do something it may not do on its own. The user picks one of the options the agent offers.
- **Question.** The agent needs information only the user has.

A pending request raises the badge to amber. The core answers a permission request when the user resolves it with one of its options: the agent continues, and the badge leaves amber once nothing is pending. A pending request also ends, and stops counting for the badge, when its session is dismissed, in which case the agent is told it was cancelled, or when its adapter goes away. The user will choose in the request panel, which is not built, so nothing in the app resolves a request yet.
