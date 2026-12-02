# Blossom ships without an Apple Developer ID

**Status:** accepted, until the Apple Developer account exists

## Context

Signing with a Developer ID and notarizing need a paid Apple Developer account. The maintainer first decided not to open one, and in December 2026 decided to pay for it; the enrollment is not through yet. Until it is, everything below holds. What changes then is specified in "With a Developer ID" of [../roadmap/distribution.md](../roadmap/distribution.md#with-a-developer-id), and this decision is replaced in the change that builds it.

## Decision

Blossom is signed ad hoc and is not notarized. It is distributed as source, and as a build that macOS treats as coming from an unidentified developer.

## Consequences

- Gatekeeper refuses the first launch of a downloaded build. The user has to allow it once in System Settings, under Privacy and Security. The installation instructions must say so, plainly and first.
- Building from source always works and needs no approval.
- Updates through Sparkle can still be verified with its own EdDSA signature, which needs no Apple account.
- A Homebrew cask in a tap of the project works, and the approval step still applies after it. The official cask repository only accepts signed and notarized apps, and Homebrew removed the flag that skipped quarantine; checked in November 2026.
- Anything that requires a Developer ID is out of reach: notarization, hardened distribution through the App Store, and entitlements Apple grants per team.
- First rejected, then chosen: a paid account.
