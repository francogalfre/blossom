# The notch

How each mode looks. When each mode appears is in [../product/notch.md](../product/notch.md).

## Shape

Black, flush with the top of the screen, with square top corners. The hardware notch is measured; on a screen without one the virtual notch is 190 by 32, centered.

The ear continues the notch to the right at the same height. With an ear, the notch keeps its bottom-left radius and the ear takes the bottom-right one, so both read as one shape.

## Idle

- Nothing running: only the hardware. Blossom draws nothing.
- Agents running: the ear, with 3 leading and 10 trailing padding and 6 between items, holding the stack, the count and the badge.

## Live

One session, promoted into the ear: its tile at 20, what it is doing at live size, and the elapsed time in secondary with tabular figures. When the agent reports a measurable step, the progress as `118 / 240` and a ring replace the time.

The text truncates with an ellipsis. The ear never grows past a third of the space to the right of the notch.

## Toast

The notch and the ear grow downward into one shape, 360 wide with a 16 radius.

- First strip: the height of the notch. The agent's tile and the badge sit at the right edge, never in the middle.
- Below: a title at title size and one secondary line at caption size.
- A toast for "needs you" adds "Hover to answer" in tertiary at the trailing edge, and does not leave: it becomes the request panel.

## Hidden

Nothing is drawn, even with agents working. Amber and red bring the ear back; green does not. In a full screen app the same rule applies.

## Context menu

Right-clicking the ear opens a menu that continues the ear downward, as wide as the ear and at least 220.

| Item | Shortcut |
|---|---|
| Settings | `⌘,` |
| Dismiss finished sessions, with their count | |
| Hide until something needs you | |
| a hairline | |
| Quit Blossom | `⌘Q` |

Items are 28 tall with radius 6 at body size. The item under the pointer takes the raised fill. This menu and the command bar are the only ways into settings and out of the app: Blossom has no Dock icon and no menu bar item.
