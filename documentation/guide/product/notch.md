# The notch

Blossom lives in the MacBook notch and shows the state of every agent session, pipeline run and plugin in one shape that grows only when something needs you.

![Blossom notch modes and attention priority](/docs/modes.jpg)

## Modes

| Mode | What you see |
|---|---|
| `hidden` | Nothing at all, not even the ear |
| `idle` | The hardware notch, plus one ear to its right while agents run |
| `live` | One working session, on both sides of the notch |
| `toast` | One short message that appears and leaves by itself |
| `panel` | A surface below the notch: peek, a request, detail, the inbox, reply, new session, a plugin panel, the context menu, first launch |
| `command` | The command bar, opened by a global shortcut |

**One mode at a time.** An open panel comes first, then hidden, then the first toast that waits, then live, then idle.

## Priority

One order of attention, reused by every list:

| State | Badge | What it means |
|---|---|---|
| **Needs you** | amber | It stopped to ask: a permission, a question, anything it cannot go on without |
| **Failed** | red | It stopped on an error |
| **Done** | green | It finished its turn; yours begins |
| **Working** | none | It is doing something |

**One badge** shows the most urgent of them, and none is drawn while everything is simply working. A session appears when its agent starts working, not when it opens, and one that is done or failed stays until you dismiss it.

## Idle

With nothing running the notch looks exactly like the hardware: on a Mac with a notch, Blossom is invisible. With agents running, **one ear** grows to the right of the notch, never to the left. It carries **one tile per agent** with a session, in the order the agents were announced, three at most, the rest folded into `+N`. A tile draws the logo of the agent on its identity color, or its initials.

## Live

One working session is promoted — the one that has worked longest, an agent before a pipeline run — and the notch grows to both sides inside the menu bar: the agent on one side, how long it has worked on the other. **Reported progress replaces the clock**, and a run shows where it is, `2 of 4`. `+N` counts the others, and the badge stays so a failure beside it is not hidden. Resting on it opens peek.

## Toast

The notch drops one message, holds it two seconds and takes it back: `Aurora Code is done · 12 min`, `Aurora Code failed` or `Aurora Code needs you`, with the reason of the agent on the second line. Toasts come one at a time and wait behind an open panel. **A toast never takes focus**, and a click on it reaches the app below. A request never waits behind one: its panel opens by itself.

## Hidden

**Hide until something needs you** draws nothing at all, even with agents working; a session that needs you or fails brings the ear back, one that completes does not. Blossom also hides with the menu bar in a full screen app, which is on by default. The command bar still opens while the notch is concealed.

## Next

- [Panels](panels.md) — peek, requests, the inbox and session detail.
- [Acting](acting.md) — replying, queueing, interrupting, starting a session, worktrees.
- [Command bar](command.md) — the command bar and every shortcut.
