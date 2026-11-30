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
- The ear grows and shrinks with the spring of the specification, and content fades in after the shape settles. With Reduce Motion on, a short cross-fade replaces the spring.
- Done when: both behaviors are visible with the mock, and toggling Reduce Motion in System Settings changes it without a restart.
