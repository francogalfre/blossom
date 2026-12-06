# Homebrew cask and Sparkle

**Status:** accepted

## Context

Blossom ships outside the App Store: it needs a non-sandboxed process that launches other programs.

## Decision

Distribution is a Homebrew cask in a tap of the project, `galfrevn/homebrew-blossom`, which installs the archive of a GitHub release. Updates use Sparkle, pinned to one version, reading the feed of the latest release and checking the EdDSA signature only the maintainer can make. A release is built, checked and signed by `.github/workflows/release.yml` and published by the maintainer; see [../roadmap/distribution.md](../roadmap/distribution.md), which also records each choice the maintainer made and what was rejected.

## Consequences

- The core decides whether a build may update: a development build, a build without the maintainer's key and an app that runs from where it cannot be replaced never check. The app only reports the facts and starts Sparkle when the snapshot allows it.
- No update is ever checked before the maintainer pastes the public half of the key into `project.yml`; a release fails until then.
- Releases are signed with a Developer ID and notarized: see [signing.md](signing.md). The first launch asks one question, and nothing in System Settings.
- The cask declares `auto_updates true`, so Sparkle updates every install and Homebrew lists the version of the tap until the maintainer updates it.
