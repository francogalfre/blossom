# Design

The rules that always hold. The values, components and layouts the owner approved are in [../design/](../design/README.md), and behavior is in [notch.md](notch.md).

## Rules

- **Theme only.** Colors, type, spacing, sizes, radii and motion come from `apps/macos/sources/presentation/theme/`. Views use no literal values. A view that needs a value the theme lacks adds the token first.
- **Type.** SF Pro, the system font, with tabular numbers. Geist Mono is bundled for code only.
- **No glow, no shadows.** State color lives only in badges, chips and borders. The app icon is the one exception: it has depth.
- **Identity is not state.** An agent's colors come from its adapter and identify it. They never express state.
- **State colors.** Amber: needs you. Red: failed. Green: done.
- **Accessibility.** Respect Reduce Motion. Every interactive element is reachable by keyboard and labeled for VoiceOver.
- **Language.** English only, and every user-facing string goes through the String Catalog.

## Craft

- Motion uses the springs defined in the theme and runs at ProMotion refresh rates.
- Sounds are subtle and optional: request, done, failure.
- Trackpad haptics (`NSHapticFeedbackManager`) on open and approve.
- Light and dark themes with a configurable accent.

None of the craft items is built yet.

## The theme is behind the design

The request panel and the three state colors use the values of the design. The ear still holds the placeholder values of the walking skeleton, and so does everything else the design has not reached yet. When code and [../design/tokens.md](../design/tokens.md) disagree, the document is right and the code is to be brought to it.
