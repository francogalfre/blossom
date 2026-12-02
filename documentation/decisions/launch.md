# First launch happens in the notch

**Status:** accepted

## Context

A wizard in a window is how every app introduces itself, and it teaches nothing about where Blossom lives.

## Decision

There is no onboarding window. On first launch Blossom opens three panels from the notch: what it is, which agents to turn on, and the global shortcut, learned by pressing it. Sound, haptics and opening at login are not asked; they keep their defaults.

[login.md](login.md) adds to the part about opening at login: it starts off, first launch does not offer it, and only the General pane of settings turns it on. How the three panels are built is in [introduction.md](introduction.md).

[introduction.md](introduction.md) says what is built: when a launch is the first, how it happens once, and which three steps there are. The step about the global shortcut is not one of them yet.

## Consequences

- The user learns the place and the shortcut by using them.
- First launch reuses the panel frame; it adds no window type.
- Settings stays the only window.
- Rejected: a three-step wizard window, drawn first and discarded.
