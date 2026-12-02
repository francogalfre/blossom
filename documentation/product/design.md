# Design

The rules that always hold. The values, components and layouts the maintainer approved are in [../design/](../design/README.md), and behavior is in [notch.md](notch.md).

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

Built so far: motion, for the ear, the toast and the request panel, the light and dark themes with the accent, in the settings window, the sound and the trackpad tap of a cue, for a toast and for a request that arrives, and the tap alone when the user approves a request or the pointer opens peek, which is counted apart from the cues.

## The theme and the design

Colors, type, spacing, sizes and radii of everything built use the values of the design: the ear, the request panel, the state colors and the settings window. No placeholder value of the walking skeleton is left. A token the code does not use yet is not in the theme: it arrives with the view that needs it. The few values the design does not give are listed as built choices in [../design/tokens.md](../design/tokens.md).

The ear and the request panel move as the design says: each arrives with a light bounce and leaves sooner, its height before its width, and what appears in it fades in over 150 ms once a third of the arrival has passed. With Reduce Motion nothing moves: a shape cross-fades to its new size in 100 ms, and what appears in it or leaves it fades with it.

When code and [../design/tokens.md](../design/tokens.md) disagree, the document is right and the code is to be brought to it.
