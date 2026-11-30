# The macOS app is fully native

**Status:** accepted

## Context

The notch needs precise control over window level, focus, screen geometry, accessibility and motion. Cross-platform interface toolkits give none of that precisely.

## Decision

The app is SwiftUI and AppKit only, for macOS 14 Sonoma or later. It is a presentation and platform layer: it renders the state the core sends and returns user intents. It contains no business rules.

## Consequences

- Full access to `NSPanel`, `NSScreen`, VoiceOver and haptics.
- Other platforms need their own interface. That is intended.
- Swift code is split into targets: `Bridge`, `Presentation`, `Platform` and the app.
- Rejected: Electron, Tauri and similar shells, which cannot guarantee the focus rule.
