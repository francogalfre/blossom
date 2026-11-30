# Blossom ships without an Apple Developer ID

**Status:** accepted

## Context

Signing with a Developer ID and notarizing need a paid Apple Developer account. The owner will not open one.

## Decision

Blossom is signed ad hoc and is not notarized. It is distributed as source, and as a build that macOS treats as coming from an unidentified developer.

## Consequences

- The first launch of a downloaded build is blocked by Gatekeeper. The user has to allow it once in System Settings, under Privacy and Security. The installation instructions must say so, plainly and first.
- Building from source always works and needs no approval.
- Updates through Sparkle can still be verified with its own EdDSA signature, which needs no Apple account.
- A Homebrew cask in a tap of the project works. Whether the official cask repository accepts an app that is not notarized has to be checked when the distribution phase starts; assume it does not.
- Anything that requires a Developer ID is out of reach: notarization, hardened distribution through the App Store, and entitlements Apple grants per team.
- Rejected: a paid account. Revisit if the Gatekeeper step keeps people from trying Blossom.
