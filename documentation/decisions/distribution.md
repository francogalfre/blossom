# Homebrew cask and Sparkle

**Status:** accepted

## Context

Blossom ships outside the App Store: it needs a non-sandboxed process that launches other programs.

## Decision

Distribution is a Homebrew cask. Updates use Sparkle. Both are prepared, not active: Sparkle is linked and embedded with automatic checks disabled in the `Info.plist`, and there is no feed, signing key or cask yet.

## Consequences

- No update code runs today.
- Activating updates needs a feed URL and an EdDSA key. There is no Developer ID and no notarization: see [signing.md](signing.md).
- No Swift updater class exists until it is used, because unused declarations fail the lint.
