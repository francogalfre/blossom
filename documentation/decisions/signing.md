# Releases are signed with a Developer ID and notarized

**Status:** accepted, December 2026. It replaces "Blossom ships without an Apple Developer ID".

## Context

Signing with a Developer ID and notarizing need a paid Apple Developer account. The maintainer first decided not to open one, so builds were signed ad hoc and not notarized: macOS blocked the first launch of a downloaded build until the user allowed it in System Settings, under Privacy and Security, the official Homebrew cask repository refused it, and the data protection keychain refused every build, so no token of a plugin was kept. In December 2026 the maintainer opened the account, as an individual, team `7DTXTY5KKV`, before the first release.

## Decision

Every release is signed with the certificate "Developer ID Application" of that team, with the hardened runtime, notarized by Apple and stapled, by the jobs `notarize` and `verify` of the release workflow. Every other build, from source, in CI and in the job that builds, stays signed ad hoc. How, and what was tried, is in "Signing with a Developer ID and notarizing" of [../roadmap/distribution.md](../roadmap/distribution.md#signing-with-a-developer-id-and-notarizing).

## Consequences

- A downloaded release opens after one confirmation that it came from the internet, as every app does, with Homebrew too. Nothing in System Settings.
- Building from source always works, needs no account and never asks.
- Updates through Sparkle are still verified with its own EdDSA signature. The certificate can deliver an update too, so it is guarded like the key of Sparkle: in the environment `release`, read by one job.
- The official Homebrew cask repository becomes possible, by its own rules of notability; the tap of the project stays the way in.
- A release keeps the tokens of plugins in the data protection keychain, through a keychain group of the team that a provisioning profile in `apps/macos/signing` authorizes. A build from source keeps none.
- The account costs 99 dollars a year, and the certificate expires on 4 January 2028; renewing it is in "What only the maintainer does" of the roadmap.
- A fork that releases its own builds needs its own account and its own files in `apps/macos/signing`; see [../forks.md](../forks.md).
