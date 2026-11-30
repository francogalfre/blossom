# Phase 1: idle

## Goal

Idle mode shows everything [../product/notch.md](../product/notch.md) says it shows.

## Scope

The badge, the overflow count, and following the screen. Each task is independent of the others.

## Out of scope

Logos, any other mode, any interaction with the ear, and visual polish beyond placeholder theme values.

## Tasks

### Badge

The core already sends `badge` in the ear: needs you, failed, done or none.

- Layers: presentation, theme.
- Add the three state colors to the theme and a badge component. Show it in the ear after the tiles.
- Done when: the mock shows no badge at first, green after its first session completes and amber after its permission request; the badge has a VoiceOver label that comes from the String Catalog; no literal value appears outside the theme.

### Overflow count

The core already sends `overflowCount`.

- Layers: presentation, theme.
- Show `+N` after the tiles when the count is above zero, in the system font with tabular numbers.
- Done when: a configuration with four or more agents shows three tiles and the right count; the text comes from the String Catalog; with three agents or fewer nothing extra is drawn.
- Note: the mock has two agents. Extend it, or add a second mock configuration, to exercise this.

### Follow the screen

The panel is positioned once, at launch.

- Layers: platform, application (Swift).
- Measure again and move the panel when the screen configuration changes: a display connected or removed, a resolution change, the lid closing.
- Done when: connecting and disconnecting an external display leaves the notch in the right place on the right screen without restarting the app; the model's notch size follows.
