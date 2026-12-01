# The notch never takes keyboard focus by itself

**Status:** accepted

## Context

Blossom appears while the user types in another app. A panel that takes focus would swallow keystrokes, and a swallowed keystroke could approve a request.

## Decision

The notch window is a borderless `NSPanel` with `.nonactivatingPanel` that never becomes main and never becomes key by itself. When it may become key is decided in [keys.md](keys.md). Single-letter shortcuts work only after an explicit interaction: a hover, a click or a global shortcut.

## Consequences

- Typing elsewhere is never interrupted.
- Keyboard access to the notch needs an explicit entry point, such as a global shortcut.
- A panel the user opened with a click keeps the keys that click armed while the pointer stays where the panel it came from was, but only to go back or close; it never answers there. See "Keeping the keys where a panel was" in [keys.md](keys.md).
- Any new window or panel must keep this rule.
