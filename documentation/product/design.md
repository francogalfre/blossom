# Design

The visual design arrives in a later phase. Until then these rules hold, and every visual value sits in the theme so the final design replaces it in one place.

Behavior is specified in [notch.md](notch.md).

## Rules

- **Theme only.** Colors, type, spacing, sizes, radii and motion come from `apps/macos/sources/presentation/theme/`. Views use no literal values. A view that needs a value the theme lacks adds the token first.
- **Type.** SF Pro, the system font, with tabular numbers. Geist Mono is bundled for code only.
- **No glow, no shadows.** State color lives only in badges, chips and borders.
- **Identity is not state.** An agent's colors come from its adapter and identify it. They never express state.
- **State colors.** Amber: needs you. Red: failed. Green: done.
- **Accessibility.** Respect Reduce Motion. Every interactive element is reachable by keyboard and labeled for VoiceOver.
- **Language.** English only, and every user-facing string goes through the String Catalog.

## Craft

- Motion uses the springs defined in the theme and runs at ProMotion refresh rates.
- Sounds are subtle and optional: request, done, failure.
- Trackpad haptics (`NSHapticFeedbackManager`) on open and approve.
- Light and dark themes with a configurable accent.

None of the craft items is built yet. The theme holds one spring and the values the tiles need.

## Current values are placeholders

The numbers in the theme today were chosen to make the skeleton visible. They carry no design intent. Replace them freely when the design arrives; do not treat them as a specification.
