# Phase 4: visual design

## Goal

What is already built looks like the approved design.

## Scope

Bring the theme to [../design/tokens.md](../design/tokens.md) and the ear to [../design/components.md](../design/components.md) and [../design/notch.md](../design/notch.md). Nothing new is built here; every later phase starts from these tokens.

Start after phase 2 merges: both edit the theme.

## Out of scope

New modes, the settings window, logos (phase 12) and the app icon asset, which belongs to distribution.

## Tasks

### Tokens

- Layers: theme.
- Every token of the specification exists in the theme under a name that says what it is for, and every placeholder value is gone. Tokens the code does not use yet are not added: they arrive with the view that needs them.
- Done when: no view holds a literal color, size, radius, font or duration; the values in use match the specification; periphery reports no unused token.

### The ear

- Layers: presentation, theme.
- Tiles, stack, count and badge match the specification: sizes, the overlap and its border, the order (tiles, count, badge), paddings, and the corner shared between notch and ear.
- Done when: a window capture of the mock with two agents, with five agents, and with each badge color matches the specification at 1×; the virtual notch draws the same shapes.

### Motion

- Layers: theme, presentation.
- The ear and the request panel grow and shrink with the springs of the specification, and content fades in after the shape settles. With Reduce Motion on, a short cross-fade replaces the spring: the shape cross-fades to its new size.
- Done when: both behaviors are visible with the mock, and toggling Reduce Motion in System Settings changes it without a restart.

Built, and recorded on macOS 26 with Reduce Motion forced in a throwaway build. Nobody has toggled the setting itself, pressed a key while a request fades in, or run it on macOS 14 or 15, so these checks are the owner's:

1. With Reduce Motion off, run `bun run dev`. The ear grows empty and then its two tiles fade in. At 4 s it grows again and the green badge fades in after. At 8 s the panel springs open empty, and the request fades in once the panel has settled.
2. Leave it running and turn on System Settings, Accessibility, Motion, Reduce Motion. Move the pointer into the panel, wait half a second and press `esc`: the panel fades away where it is, without shrinking, and the ear is left. Move the pointer onto the ear: the panel fades in at its full size, with the request in it.
3. Turn the setting off, again without quitting, and repeat: the panel now shrinks and grows with its spring. At the moment the setting changes, the tiles, the badge and the footer of an open request are drawn again: they fade once in place when it turns on, and leave and come back within half a second when it turns off.
4. Quit with ctrl-c and run `bun run dev` with the setting on: the ear fades in at its full size with its tiles, and nothing grows.
5. Keys while the new request is still invisible. Run the app with `adapters/mock/overflow.json`, as [../contributing.md](../contributing.md) says, and wait for the second request, at 10 s. Move the pointer into the panel, wait half a second, then press `Tab` twice within a third of a second: the caption advances by one at each press, from "Request 1 of 2" to "2 of 2" and back to "1 of 2", or from 1 to 2 to 3 while the third request of that script is pending, between 14 s and 20 s. A press that changes nothing was lost. Press `Tab` and then `esc` just as fast: the panel closes.
6. On macOS 14 or 15 with Reduce Motion on, repeat step 2. If the notch or the ear blinks when the panel fades, the cross-fade relies on something those systems do differently; it is described in [../troubleshooting.md](../troubleshooting.md).
