# Phase 10: distribution

## Goal

Someone who is not a developer installs Blossom, and it keeps itself up to date.

## Constraint

Blossom has no Apple Developer ID. Builds are signed ad hoc and are not notarized; see [../decisions/signing.md](../decisions/signing.md). Two things follow, checked in November 2026:

- macOS blocks the first launch of a downloaded build. The user allows it once in System Settings, under Privacy and Security.
- The official Homebrew cask repository only accepts apps that are signed and notarized, and Homebrew no longer offers a flag to skip quarantine. Blossom can live in a tap of its own, and the approval step still applies after `brew install`.

Every way of installing must say this before the user meets the dialog.

The maintainer chose, in December 2026: Homebrew as the way in, through a tap of the project; no Apple Developer account for now, so every build is signed ad hoc; Apple silicon only, because the app carries the arm64 Bun that runs its adapters in `Contents/Helpers` and a second runtime for Intel is not worth its 94 MB; and the EdDSA key of Sparkle is the maintainer's alone.

## Scope

Release builds, the app icon, the update feed, a Homebrew tap and the installation instructions.

The release workflow, the icon and the tap do not depend on other phases. Turning updates on needs the About pane of phase 5.

## Out of scope

Notarization, the Mac App Store, and the official Homebrew cask repository. Intel Macs. Windows and Linux packages.

## Tasks

### The app icon

- Layers: the macOS app resources.
- Build the icon set from [../design/icon.svg](../design/icon.svg), with the simplifications [../design/icon.md](../design/icon.md) asks for at small sizes, and ship it in the bundle.
- Done when: Finder, the About pane and the approval dialog show the icon at every size, and the source stays the only file edited by hand.

### Release builds

- Layers: the repository workflows, the macOS app.
- A workflow builds the app in release mode for Apple silicon when a version tag is pushed, signs it ad hoc, packs it and attaches it to a GitHub release. The version comes from one place and reaches the bundle and the release name. How the workflow is split, what each job checks and where its secret lives is in "The release workflow" below.
- A release build is the first one that reconciles the login items when it starts, see [../decisions/login.md](../decisions/login.md). That path has only run in tests. Check it by hand with the first build: with the switch "Open Blossom at login" on, Blossom appears in the login items of System Settings after a launch; removed there, it is back after the next launch; with the switch off it leaves and stays out. Note which status the system reports for an ad hoc signed app, and correct the decision if it is not what it assumes.
- Opening Blossom again while it runs opens the settings window, see [../product/notch.md](../product/notch.md). Check by hand with the first build: it opens from Spotlight and from Finder; after closing it with `⌘W` the app that was in front has the keyboard again, and `⌘Q` pressed then quits that app and not Blossom; opening Blossom again while settings is already open brings it to the front; after switching to another app while settings is open and opening Blossom again, `⌘W` gives the keyboard to that other app; and logging in with "Open Blossom at login" on does not open it by itself, also when the system reopens the apps of the last session.
- The virtual notch takes its height from the screen, see [../product/notch.md](../product/notch.md). Check by hand on a display without a notch: the ear and live end where the menu bar ends, with the menu bar shown and with it set to hide.
- Done when: pushing a tag produces a release with one download that launches on a clean Mac after the approval step, and the workflow needs no secret other than the update key below; the check of the login items above was done.

### The runtime and the packages of the adapters

- Layers: the macOS app resources, the repository workflows.
- The app carries the Bun that runs its adapters, `Contents/Helpers/bun`, and the packages, `Contents/Resources/adapters`; see [../decisions/packages.md](../decisions/packages.md). Xcode signs the runtime when it copies it, with the identity of the app, and the packages are resources sealed by the signature of the app. Nothing inside the app is written while it runs: packages of the catalog go next to the configuration file.
- Signed ad hoc, as today, `codesign --verify --deep --strict` passes and the runtime starts. Signing with a Developer ID later changes only the identity: the runtime is already a separate executable in a place `codesign` signs, and needs no other layout.
- What notarization will need, not done: the hardened runtime on the app and on the runtime, and for the runtime the entitlements its own signature from Bun carries, which its JIT needs: `com.apple.security.cs.allow-jit`, `allow-unsigned-executable-memory`, `disable-executable-page-protection`, `disable-library-validation` and `allow-dyld-environment-variables`; each one to be checked and dropped when the adapters run without it. An entitlements file for the runtime alone, given to its copy phase, keeps them off the app.
- Intel is out, by decision: the runtime of this machine is the one copied, arm64, and the release builds only arm64. Adding Intel later takes the runtime for x86_64 too, `@oven/bun-darwin-x64` of the same version, about 94 MB, joined with `lipo` or shipped as a second app. The cask says `depends_on arch: :arm64`, so Homebrew refuses an Intel Mac before downloading.
- Done when: a release build starts its adapters on a clean Apple silicon Mac with no Bun; once there is a Developer ID, the notarized build passes `spctl --assess`.

### The release workflow

- Layers: the repository workflows.
- `.github/workflows/release.yml` starts when a tag `v<major>.<minor>.<patch>` is pushed, and only then. It has four jobs in a row, each needing the one before. No job holds a secret and a permission to write at once, and the one job that holds the secret runs no code of the repository and none of its dependencies: building runs `bun install`, the build scripts of crates and the script phases of Xcode, any of which a compromised dependency could use to leave something behind on the runner, so the key never reaches the job that builds. Every action is pinned by its SHA and listed in [../architecture/pipeline.md](../architecture/pipeline.md#actions-and-permissions), like those of CI, every checkout sets `persist-credentials: false`, and the workflow gives `contents: read` unless a job says otherwise.

| Job | Permissions | Secret | Checks, and fails when one does not hold |
|---|---|---|---|
| `check` | `contents: read` | none | It checks out the tag with its whole history and every tag, `fetch-depth: 0`, which the two checks of history below need. The tag has the shape `v1.2.3`, with no leading zeros and nothing after. The commit of the tag is on `main`: `git merge-base --is-ancestor` against `origin/main`. `MARKETING_VERSION` in `apps/macos/project.yml` is the tag without its `v`. `CURRENT_PROJECT_VERSION` is higher than in the last release, since Sparkle compares that number: the last release is the nearest tag `v*` before this commit, `git describe --tags --abbrev=0 --match 'v*' <sha>^`, and its number is read from `git show <tag>:apps/macos/project.yml`; the first release has none and passes. [../changelog.md](../changelog.md) has a section `## [1.2.3] - YYYY-MM-DD` for that version, with a date that is not in the future and at least one line, and a link for it at the end. `bun run lint`, `build` and `test` pass on that commit, on a Mac runner. It writes the notes, the text of that section, to a file, and hands the notes and the full SHA of the commit to the next job. |
| `build` | `contents: read` | none | The tag still names the SHA `check` saw: a tag moved between the two jobs stops the release. It builds the app in the configuration Release for arm64, see "Apple silicon only" below, packs it, and then checks what it packed, not what it built: it unpacks the archive into an empty folder and, on the app inside, runs `codesign --verify --deep --strict`, `lipo -archs` on the executable of the app and on `Contents/Helpers/bun`, which must say `arm64` and nothing else, reads `CFBundleShortVersionString`, which must be the version of the tag, and runs `Blossom --selftest`, which must exit with 0; see [../architecture/pipeline.md](../architecture/pipeline.md#checking-a-built-app). It writes the feed with its one item, the notes and an empty place for the signature, and hands over the archive, the feed, the notes and a file of SHA-256 sums of the three. |
| `sign` | `contents: read` | the private EdDSA key of Sparkle, from the environment `release` | It checks out nothing. It downloads what `build` handed over and checks it against the sums. It downloads the archive of the Sparkle release that `project.yml` pins from the releases of Sparkle on GitHub, checks it against a SHA-256 written in the workflow, and takes `sign_update` from it. It writes the key to a file of mode `0600` in `$RUNNER_TEMP`, signs the archive with `sign_update`, and deletes the file in the same step; it never echoes the key and never uploads it. It hands over the signature and the length of the archive, and nothing else. |
| `publish` | `contents: write` | none | The sums of what `build` handed over match. The tag still names the same SHA. It puts the signature in its place in the feed with a fixed substitution, no code of the repository. It creates the release as a draft, named after the version, with the notes as its text, uploads the archive and the feed, downloads both again from the draft and compares them with the sums and with the feed it wrote, and only then publishes the draft. A failure at any step leaves a draft, never a published release. |

- **Signing ad hoc needs no secret.** `CODE_SIGN_IDENTITY` is `-` in `project.yml`, and `codesign` signs with it inside the runner that builds. The one secret of the workflow is the key of Sparkle.
- **The key of Sparkle** lives only as a secret of the GitHub environment `release`, which the maintainer creates with themselves as the required reviewer and with deployments allowed only from tags `v*`. Only `sign` names the environment, so a release waits for the maintainer's approval before the key reaches a runner, and a workflow started from a branch or a pull request never sees it. The public half goes into `project.yml` as `SUPublicEDKey`.
- **Who can start a release.** A ruleset of the repository lets only the maintainer create, move or delete tags `v*`; with the environment above, a release needs the maintainer twice, to tag and to approve the signature.
- **Artifacts between jobs** go through `actions/upload-artifact`, already pinned in the table of [../architecture/pipeline.md](../architecture/pipeline.md#actions-and-permissions), and `actions/download-artifact`, which is not yet: it is pinned by its SHA and added to that table in the change that writes the workflow. Each job checks the sums of what it downloads, so an artifact replaced between two jobs stops the release.
- **One archive.** Without notarization a disk image adds a step and nothing else: the release publishes one `Blossom-<version>.zip`, made with `ditto -c -k --keepParent` so the signature and the attributes survive, and the cask and the feed both point to it. A disk image comes back with a Developer ID, when it can be notarized and stapled.
- **Notes.** The text of a release, on GitHub, in the feed and in the dialog of Sparkle, is the section of the version in [../changelog.md](../changelog.md), and nothing else writes it. A tag without its section fails in `check`, before anything is built.
- **The tap.** The cask is not updated by this workflow: writing to another repository needs a token, and the job that has the token would hold a secret and write at once. For the first releases the maintainer updates the version and the `sha256` of the cask by hand, from the sums the release publishes. A fifth job, with a token of its own limited to the tap and nothing else, can do it later.
- Done when: a tag on `main` with its section in the changelog produces a published release with the archive and the feed; a tag on another branch, a tag whose version is not the bundle's, a tag without a dated section and a build whose `--selftest` fails each stop before anything is published; only `sign` names the environment `release`, and it checks out nothing; and the logs show no secret.

#### Apple silicon only

- Today `crates/bridge/xcframework.sh` builds the core for arm64 and x86_64 and joins both, and `project.yml` sets no `ARCHS`, so a build in Release is universal for the code of the app while the runtime it carries is arm64 alone, and `lipo -archs` would not say `arm64` alone.
- The release gets arm64 by setting `ARCHS: arm64` for the configuration Release in `project.yml`. The linker then takes only the arm64 slice of the static library of the core. The x86_64 slice stays in the xcframework: a contributor on an Intel Mac still builds and runs Blossom from source in Debug, with the Bun of that Mac as the runtime, and the release never links it. Dropping it from the xcframework would save the release some minutes of build and nothing in the app.
- Sparkle comes as a framework already built for both architectures, and `codesign` seals it as it is; the check of `lipo` covers the executable of the app and the runtime, not the frameworks inside.
- Not done yet: `ARCHS` is set in the change that writes the workflow, together with the check of `lipo`, so the two cannot disagree.

### Updates

- Layers: platform, presentation, the repository workflows.
- Sparkle verifies each update with its own EdDSA signature, which needs no Apple account. The release workflow signs the build and publishes the feed. The app checks it from the About pane, and automatically when the user turns that on. The updater code arrives here, with its first use.
- The private key is the maintainer's. It lives in the secrets of the environment `release`, on their Mac, and nowhere else; never in the repository, a log or a build artifact.
- An app signed ad hoc has a designated requirement that is the hash of its own code, so no two builds share one. Sparkle 2.10.1 installs an update that passes either the EdDSA signature against the old app's key or the old app's designated requirement, and refuses one that passes EdDSA only when its code signature is invalid; ad hoc, only EdDSA can pass, and that is enough. Read in its source and checked with `codesign --verify -R` on two builds, not with Sparkle itself, so it is still confirmed with the first two releases, before the feed is announced. A self-signed certificate would let its holder pass the second check without the EdDSA key and keeps no token across updates; see [signin.md](signin.md#the-keychain-of-an-ad-hoc-build). Releases stay ad hoc.
- Installed with Homebrew, the app updates itself too, and the cask says `auto_updates true`, so `brew upgrade` leaves it to Sparkle unless asked with `--greedy`. One way of updating for everyone keeps one path to test, and Sparkle checks a signature that only the maintainer can make, where the cask checks a sum written in the tap. Homebrew then lists an older version than the one that runs until the cask is updated, which is how it treats every app that updates itself.
- Done when: a build of one version finds, verifies and installs the next from the feed; a build with a wrong signature is refused; with automatic checks off, nothing contacts the network.

### Where the app runs from

- Layers: platform, application, presentation.
- An app that macOS has not seen moved by the user, opened while it still carries the quarantine of its download, runs from a random read-only copy, App Translocation. An app opened from a disk image runs from a read-only volume. An app in a folder the user cannot write cannot be replaced either. In all three, Sparkle can find an update and then cannot put it in place.
- **The facts come from the platform**, which knows the bundle and the file system and decides nothing: whether the path of the bundle is inside an `AppTranslocation` folder, whether its volume is read only (`volumeIsReadOnlyKey` of the URL of the bundle), and whether the user may write the folder that holds it. The app reports them to the core once at launch, as a signal.
- **The rule lives in the core**: with any of the three, updates cannot be installed from there. The state says so with the reason, and the About pane neither checks nor offers an update; it says, instead of the button: "Blossom cannot update itself from where it is. Move it to the Applications folder, open it from there, and check again." For a folder the user cannot write: "Blossom cannot update itself in this folder. Move it to a folder you can change, such as Applications." Both sentences go through the String Catalog. Automatic checks stay off while it holds, so nothing contacts the network for an update that could not be installed.
- **Under Homebrew it matters less**: `brew install` puts the app in `/Applications`, which the user can write, and `brew upgrade --greedy` replaces it in place. Whether a cask install still runs translocated at its first launch, before the approval of Privacy and Security clears the quarantine, is to be checked by hand with the first release; the rule above covers it either way.
- Done when: a test of the reducer shows each of the three facts turning updates off with its reason; by hand, the app opened from the archive in Downloads and from a disk image shows the sentence, and the same app moved to Applications offers to check.

### A Homebrew tap

- Layers: a separate repository for the tap.
- A cask in the project's own tap installs the release build. Its caveats explain the approval step.
- The cask names the archive of the release by its version and its `sha256`, says `depends_on arch: :arm64` and `depends_on macos: ">= :sonoma"`, `auto_updates true`, and caveats that say, first, that macOS will block the first launch and where to allow it, and then that `brew uninstall` removes only the app.
- **Taking everything out.** `brew uninstall --zap` runs the `zap` of the cask. An uninstall mode of the app itself, `Blossom --uninstall`, says what it will remove before it removes it; see [../decisions/removal.md](../decisions/removal.md). The caveats point to it, and the `zap` stays a list of paths Homebrew deletes, kept short and owned by Blossom alone: never the files of the tools whose hooks Blossom wrote, which only the app knows how to edit.
- Done when: `brew install` from the tap puts Blossom in Applications, and the caveats are shown at the end.

### Homebrew, against a notarized disk image

What changes with the choice of a tap and ad hoc signing, against the usual notarized disk image:

| | Tap, signed ad hoc | Notarized disk image |
|---|---|---|
| Account | None | A paid Apple Developer account |
| First launch | Blocked; the user allows it once in Privacy and Security, after `brew install` too | Opens after one confirmation |
| What is published | One archive, `.zip`, and the feed | A signed, notarized and stapled `.dmg`, and the feed |
| Secrets of the release | The key of Sparkle | The key of Sparkle, the certificate of the Developer ID and its password, and a key of App Store Connect for the notary |
| Steps of `build` and `sign` | `build` builds, packs and verifies; `sign` signs the archive for Sparkle | `build` the same, with the hardened runtime and the entitlements of the runtime; `sign` also signs the app again with the Developer ID, sends it to the notary and waits for Apple, then `stapler staple` and `spctl --assess`, all without code of the repository |
| Homebrew | A tap of the project; the official repository refuses it | The official repository accepts it |
| Updates | Sparkle, by its EdDSA signature | The same, and the code signature of the Developer ID too |

Nothing in the four jobs depends on the left column alone: adding a Developer ID adds secrets and steps to `sign`, the one job that holds secrets, and leaves `check`, `build` and `publish` as they are.

### Installing, explained

- Layers: documentation.
- The README gains an installation section with the three ways in: the tap, the download, and building from source. The approval step comes first, with the exact place in System Settings, and says why it is needed.
- Done when: someone who never used Blossom gets from the README to a tile in the notch without help.

## Open questions

The maintainer already decided what the start of this file says: the tap, ad hoc signing, Apple silicon only and a Sparkle key of their own. What is left is theirs too; the tasks above take the answer in parentheses until then.

| Question | Why it matters |
|---|---|
| Where is the update feed hosted: a file of the latest release, `releases/latest/download/appcast.xml`, a file in the repository, or GitHub Pages? (The latest release.) | The feed address is compiled into every build and is hard to change later. |
| When does the maintainer make the key, with Sparkle's `generate_keys` on their Mac, and the environment `release`, with themselves as its required reviewer? (Before the first tag.) | No release can be signed before both exist. |
| Which version of Sparkle, and where does `sign_update` come from? (The exact version `project.yml` pins, with `exactVersion` instead of today's `from: 2.6.0`, and `sign_update` from the archive of that same release on GitHub, checked by a SHA-256 in the workflow.) | With a range the app can link one version of Sparkle and the release sign with the tools of another, and a tool downloaded without a sum is code that sees the key. |
| Which runner and which Xcode build a release? (A pinned label, `macos-15` today, and a pinned Xcode by `DEVELOPER_DIR`, never `macos-latest` and the default Xcode, which move without a change here.) | The release must be built by the same tools each time, and by tools CI also builds with. |
| Which version numbers: `0.1.0` and up, or dates? (`0.1.0` and up.) | The first tag fixes the scheme, and `CURRENT_PROJECT_VERSION` must grow with every release for Sparkle. |
| Are there prereleases, such as `v0.2.0-beta.1`? (No: the shape of the tag refuses them until the maintainer wants a channel of betas, which Sparkle and the cask would each need too.) | A tag the workflow does not expect must stop it, not publish a release by mistake. |
| Who may push a tag `v*`? (Only the maintainer, through a ruleset of tags.) | Anyone who can push the tag can start a release, and with the environment the maintainer still approves its signature. |
| Must a release carry a real key of the catalog? (Yes, once the catalog is set up: `check` then fails on the marker of `keys.rs`, which `--selftest` allows so that builds of `main` pass.) | A release with the marker can never trust a catalog. |
| One archive, `.zip`, or a disk image too? (One archive, until there is a Developer ID.) | A disk image without notarization adds a step and no trust. |
| Does an install from Homebrew update itself with Sparkle, or only with `brew upgrade`? (Itself, with `auto_updates true` in the cask.) | Two ways of updating are two paths to test, and the cask then lags behind the app. |
| Is the cask updated by hand, or by a fifth job with a token limited to the tap? (By hand, for the first releases.) | A token that writes another repository is a second secret, which must not sit in a job that also writes this one. |
| Is the tap `galfrevn/homebrew-blossom`, so that `brew install galfrevn/blossom/blossom` installs it? (Yes.) | The name of the tap is in every installation instruction. |
