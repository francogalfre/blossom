# Phase 10: distribution

## Goal

Someone who is not a developer installs Blossom, and it keeps itself up to date.

## Constraint

Blossom has no Apple Developer ID. Builds are signed ad hoc and are not notarized; see [../decisions/signing.md](../decisions/signing.md). Two things follow, checked in November 2026:

- macOS blocks the first launch of a downloaded build. The user allows it once in System Settings, under Privacy and Security.
- The official Homebrew cask repository only accepts apps that are signed and notarized, and Homebrew no longer offers a flag to skip quarantine. Blossom can live in a tap of its own, and the approval step still applies after `brew install`.

Every way of installing must say this before the user meets the dialog.

## Scope

Release builds, the app icon, the update feed, a Homebrew tap and the installation instructions.

The release workflow, the icon and the tap do not depend on other phases. Turning updates on needs the About pane of phase 5.

## Out of scope

Notarization, the Mac App Store, and the official Homebrew cask repository. Windows and Linux packages.

## Tasks

### The app icon

- Layers: the macOS app resources.
- Build the icon set from [../design/icon.svg](../design/icon.svg), with the simplifications [../design/icon.md](../design/icon.md) asks for at small sizes, and ship it in the bundle.
- Done when: Finder, the About pane and the approval dialog show the icon at every size, and the source stays the only file edited by hand.

### Release builds

- Layers: the repository workflows, the macOS app.
- A workflow builds the app in release mode for Apple silicon and Intel when a version tag is pushed, signs it ad hoc, packs it and attaches it to a GitHub release. The version comes from one place and reaches the bundle and the release name.
- A release build is the first one that reconciles the login items when it starts, see [../decisions/login.md](../decisions/login.md). That path has only run in tests. Check it by hand with the first build: with the switch "Open Blossom at login" on, Blossom appears in the login items of System Settings after a launch; removed there, it is back after the next launch; with the switch off it leaves and stays out. Note which status the system reports for an ad hoc signed app, and correct the decision if it is not what it assumes.
- Opening Blossom again while it runs opens the settings window, see [../product/notch.md](../product/notch.md). Check by hand with the first build: it opens from Spotlight and from Finder; after closing it with `⌘W` the app that was in front has the keyboard again, and `⌘Q` pressed then quits that app and not Blossom; opening Blossom again while settings is already open brings it to the front; after switching to another app while settings is open and opening Blossom again, `⌘W` gives the keyboard to that other app; and logging in with "Open Blossom at login" on does not open it by itself, also when the system reopens the apps of the last session.
- The virtual notch takes its height from the screen, see [../product/notch.md](../product/notch.md). Check by hand on a display without a notch: the ear and live end where the menu bar ends, with the menu bar shown and with it set to hide.
- Done when: pushing a tag produces a release with one download that launches on a clean Mac after the approval step, and the workflow needs no secret other than the update key below; the check of the login items above was done.

### The runtime and the packages of the adapters

- Layers: the macOS app resources, the repository workflows.
- The app carries the Bun that runs its adapters, `Contents/Helpers/bun`, and the packages, `Contents/Resources/adapters`; see [../decisions/packages.md](../decisions/packages.md). Xcode signs the runtime when it copies it, with the identity of the app, and the packages are resources sealed by the signature of the app. Nothing inside the app is written while it runs: packages of the catalog go next to the configuration file.
- Signed ad hoc, as today, `codesign --verify --deep --strict` passes and the runtime starts. Signing with a Developer ID later changes only the identity: the runtime is already a separate executable in a place `codesign` signs, and needs no other layout.
- What notarization will need, not done: the hardened runtime on the app and on the runtime, and for the runtime the entitlements its own signature from Bun carries, which its JIT needs: `com.apple.security.cs.allow-jit`, `allow-unsigned-executable-memory`, `disable-executable-page-protection`, `disable-library-validation` and `allow-dyld-environment-variables`; each one to be checked and dropped when the adapters run without it. An entitlements file for the runtime alone, given to its copy phase, keeps them off the app.
- Intel: the runtime of this machine is the one copied, arm64. A universal app needs the runtime for x86_64 too, `@oven/bun-darwin-x64` of the same version, about 94 MB, joined with `lipo` or shipped as a second app; nothing downloads it yet.
- Done when: a release build of each architecture starts its adapters on a clean Mac with no Bun, and the notarized build passes `spctl --assess`.

### Updates

- Layers: platform, presentation, the repository workflows.
- Sparkle verifies each update with its own EdDSA signature, which needs no Apple account. The release workflow signs the build and publishes the feed. The app checks it from the About pane, and automatically when the user turns that on. The updater code arrives here, with its first use.
- The private key is the maintainer's. It lives in the repository secrets and nowhere else; never in the repository, a log or a build artifact.
- Done when: a build of one version finds, verifies and installs the next from the feed; a build with a wrong signature is refused; with automatic checks off, nothing contacts the network.

### A Homebrew tap

- Layers: a separate repository for the tap.
- A cask in the project's own tap installs the release build. Its caveats explain the approval step.
- Done when: `brew install` from the tap puts Blossom in Applications, and the caveats are shown at the end.

### Installing, explained

- Layers: documentation.
- The README gains an installation section with the three ways in: the tap, the download, and building from source. The approval step comes first, with the exact place in System Settings, and says why it is needed.
- Done when: someone who never used Blossom gets from the README to a tile in the notch without help.

## Open questions

| Question | Why it matters |
|---|---|
| Where is the update feed hosted: a file in the repository, or GitHub Pages? | The feed address is compiled into every build and is hard to change later. |
| Who creates the Sparkle key and adds it to the repository secrets? | Only the maintainer should ever hold it. |
| Which version numbers: `0.1.0` and up, or dates? | The first tag fixes the scheme. |
