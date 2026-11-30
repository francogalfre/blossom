# Design

The visual design arrives in a later phase. Until then these rules hold, and every visual value sits in the theme so the final design replaces it in one place.

## The notch

- Modes: `hidden`, `idle`, `live`, `toast`, `panel` (peek, request, detail) and `command`. Only `idle` exists.
- In `idle` with nothing running, the notch looks exactly like the hardware.
- With activity, one ear on the right shows stacked agent tiles: three at most, then `+N`, and a small status badge.
- Badge colors: amber means an agent needs you, red means it failed, green means it is done.
- On screens without a notch Blossom draws a virtual one centered at the top.

## Rules

- **Theme only.** Colors, type, spacing, sizes, radii and motion come from `apps/macos/sources/presentation/theme/`. Views use no literal values.
- **Type.** SF Pro, the system font, with tabular numbers. Geist Mono is bundled for code only.
- **No glow, no shadows.** State color lives only in badges, chips and borders.
- **Identity is not state.** An agent's colors come from its adapter and identify it. They never express state.
- **Focus.** A panel that opens by itself never takes keyboard focus. It is an `NSPanel` with `.nonactivatingPanel`. Single-letter shortcuts work only after an explicit interaction: hover, click or a global shortcut.
- **Accessibility.** Respect Reduce Motion. Every interactive element is reachable by keyboard and labeled for VoiceOver.
- **Language.** English only, and every user-facing string goes through the String Catalog.

## Craft

- Motion uses the springs defined in the theme and runs at ProMotion refresh rates.
- Sounds are subtle and optional: request, done, failure.
- Trackpad haptics on open and approve.
- Light and dark themes with a configurable accent.
