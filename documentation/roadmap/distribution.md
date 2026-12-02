# Phase 10: distribution

## Goal

Someone who is not a developer installs Blossom, and it keeps itself up to date.

## Constraint

Blossom has no Apple Developer ID. Builds are signed ad hoc and are not notarized; see [../decisions/signing.md](../decisions/signing.md). Two things follow, checked in November 2026:

- macOS blocks the first launch of a downloaded build. The user allows it once in System Settings, under Privacy and Security.
- The official Homebrew cask repository only accepts apps that are signed and notarized, and Homebrew no longer offers a flag to skip quarantine. Blossom can live in a tap of its own, and the approval step still applies after `brew install`.

Every way of installing must say this before the user meets the dialog.

The maintainer chose, in December 2026: Homebrew as the way in, through a tap of the project; no Apple Developer account for now, so every build is signed ad hoc; Apple silicon only, because the app carries the arm64 Bun that runs its adapters in `Contents/Helpers` and a second runtime for Intel is not worth its 94 MB; and the EdDSA key of Sparkle is the maintainer's alone. The rest of what this phase needed, the maintainer decided too; see "Decisions of the maintainer" at the end.

## State

Built: the release workflow, its rehearsal in pull requests, the checks of what it packs, updates with Sparkle, the rule of where the app runs from, the text of the cask and the installation guide. Not built: the app icon. Not done, because only the maintainer can: the key of Sparkle, the environment `release`, the rule of tags, the repository of the tap and the first release; see "What only the maintainer does". Nothing here has run against a real tag: what only the first release will tell is under "Known only after the first release".

## Scope

Release builds, the app icon, the update feed, a Homebrew tap and the installation instructions.

## Out of scope

Notarization, the Mac App Store, and the official Homebrew cask repository. Intel Macs. Windows and Linux packages. Prereleases. Updating the cask from the workflow.

## Tasks

### The app icon

- Layers: the macOS app resources.
- Build the icon set from [../design/icon.svg](../design/icon.svg), with the simplifications [../design/icon.md](../design/icon.md) asks for at small sizes, and ship it in the bundle.
- Done when: Finder, the About pane and the approval dialog show the icon at every size, and the source stays the only file edited by hand.
- Not built.

### Release builds

- Layers: the repository workflows, the macOS app.
- Built. A tag `v<major>.<minor>.<patch>` pushed on `main` starts `.github/workflows/release.yml`, which builds the app in the configuration Release for Apple silicon, signed ad hoc, packs it and attaches it to a draft release; the maintainer checks the draft and publishes it. The version comes from one place, `MARKETING_VERSION` in `apps/macos/project.yml`, which the bundle, the tag, the name of the release, the archive and the feed all carry; `check` fails when the tag says another. How the workflow is split, what each job checks and where its secret lives is in "The release workflow" below.
- `bunx turbo run release --filter=@blossom/macos` builds the release app on a Mac as the workflow does: everything `build` needs, then `xcodebuild` in Release into `apps/macos/build/Build/Products/Release/Blossom.app`.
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

- Layers: the repository workflows, `scripts/release.ts`.
- Built. `.github/workflows/release.yml` starts when a tag `v*` is pushed, and runs four jobs in a row, each needing the one before. No job holds a secret and a permission to write at once, and the one job that holds the secret runs no code of the repository and none of its dependencies: building runs `bun install`, the build scripts of crates and the script phases of Xcode, any of which a compromised dependency could use to leave something behind on the runner, so the key never reaches the job that builds. Every action is pinned by its SHA and listed in [../architecture/pipeline.md](../architecture/pipeline.md#actions-and-permissions), every checkout sets `persist-credentials: false`, the workflow gives `contents: read` unless a job says otherwise, and every value from the event reaches a shell through an environment variable, never pasted into the script.
- The checks that read files of the repository are `bun scripts/release.ts check` and `pack`, which a laptop runs the same way, with their tests in `scripts/tests/release.ts`.

| Job | Runner | Permissions | Secret | Checks, and fails when one does not hold |
|---|---|---|---|---|
| `check` | `macos-26`, Xcode 26.5 | `contents: read` | none | It checks out the tag with its whole history and every tag, `fetch-depth: 0`. `release.ts check <tag>`: the tag has the shape `v1.2.3`, with no leading zeros and nothing after, so a prerelease such as `v0.2.0-beta.1` stops here; `MARKETING_VERSION` is the tag without its `v`; the commit is on `main`, `git merge-base --is-ancestor HEAD origin/main`; `CURRENT_PROJECT_VERSION` is higher than in the last release, the nearest tag `v*` before this commit, `git describe --tags --abbrev=0 --match 'v*' HEAD^`, read with `git show <tag>:apps/macos/project.yml`, and the first release has none and passes; [../changelog.md](../changelog.md) has a section `## [1.2.3] - YYYY-MM-DD` with a real date that is not in the future, at least one line, and a link `[1.2.3]: ` at the end; `KEYS` in `crates/infrastructure/src/catalog/keys.rs` does not hold `MARKER`; `SUPublicEDKey` in `project.yml` is 32 bytes in base64, not the marker; and the version of Sparkle `project.yml` pins is the one the workflow downloads to sign. Then `lint`, `build` and `test` of every workspace, the adapters one task at a time as in CI. It hands over the full SHA of the commit, the version and the SHA-256 of the notes. |
| `build` | `macos-26`, Xcode 26.5 | `contents: read` | none | It checks out the SHA `check` saw, and stops when the tag no longer names it, read with `git ls-remote`. It builds the release app with `bunx turbo run release --filter=@blossom/macos` and runs `release.ts pack`, which packs it with `ditto -c -k --keepParent` into `Blossom-<version>.zip`, unpacks that archive into an empty folder and checks the app inside, not the one it built: `codesign --verify --deep --strict`; `lipo -archs` of the executable and of `Contents/Helpers/bun` says `arm64` and nothing else; `CFBundleShortVersionString` and `CFBundleVersion` are the version and the build of `project.yml`; and `Blossom --selftest` exits with 0, see [../architecture/pipeline.md](../architecture/pipeline.md#checking-a-built-app). It writes the feed with its one item, `appcast.xml`, the notes, `notes.md`, and `sums.txt`, the SHA-256 of the three. The notes must have the SHA-256 `check` handed over. It uploads the four files as the artifact `release` and hands over the SHA-256 of `sums.txt` as an output of the job, so an artifact replaced between two jobs, sums included, stops the next one. |
| `sign` | `macos-26` | `contents: read` | `SPARKLE_PRIVATE_KEY`, from the environment `release` | It checks out nothing. It downloads the artifact and checks `sums.txt` against the output of `build`, then every file against `sums.txt`. It downloads `Sparkle-2.10.1.tar.xz` from the releases of Sparkle on GitHub, checks it against the SHA-256 written in the workflow, and takes `bin/sign_update` from it. It pipes the key to `sign_update --ed-key-file - -p`, so the key is never written to a file, and hands over the signature and the length of the archive, and nothing else. |
| `publish` | `ubuntu-24.04` | `contents: write` | none | It checks out nothing and runs no code of the repository. It checks the sums as `sign` does, and that the tag still names the SHA of `check`. The signature must be 88 characters of base64 and the length a number that the feed already says; it puts the signature in its one empty place in the feed with `sed`. It creates the release as a draft, `gh release create --draft --verify-tag`, named "Blossom <version>", with the notes as its text, uploads the archive and the feed, downloads both again from the draft and compares them with the sums and with the feed it wrote. It stops there: the maintainer publishes the draft. A failure at any step leaves at most a draft, never a published release. |

- **A rehearsal in pull requests.** The same workflow runs on a pull request that changes `release.yml`, `scripts/release.ts`, `apps/macos/project.yml` or `apps/macos/package.json`. `check` runs `release.ts check` without a tag, which skips the tag, the history, the dated section and the keys and says so, takes the notes from the dated section of the version or else from Unreleased, and runs `lint`, `build` and `test`; `build` builds, packs, checks and uploads exactly as for a tag. `sign` and `publish` do not start, so a pull request never reaches the environment, the key or a token that writes. `bun scripts/release.ts pack apps/macos/build/Build/Products/Release/Blossom.app <folder>` does the same on a Mac.
- **Runner and Xcode.** The release builds on `macos-26` with `DEVELOPER_DIR=/Applications/Xcode_26.5.app/Contents/Developer`, the runner and Xcode the `macos` job of CI builds and tests with, both pinned there too; never `macos-latest` or the default Xcode of an image, which move without a change here. Moving them is one change to both workflows and to [../architecture/pipeline.md](../architecture/pipeline.md).
- **Signing ad hoc needs no secret.** `CODE_SIGN_IDENTITY` is `-` in `project.yml`, and `codesign` signs with it inside the runner that builds. The one secret of the workflow is the key of Sparkle.
- **The key of Sparkle** lives only as the secret `SPARKLE_PRIVATE_KEY` of the GitHub environment `release`, which the maintainer creates with themselves as the required reviewer and with deployments allowed only from tags `v*`. Only `sign` names the environment, so a release waits for the maintainer's approval before the key reaches a runner, and a workflow started from a branch or a pull request never sees it. The public half goes into `project.yml` as `SUPublicEDKey`.
- **Who can start a release.** A ruleset of the repository lets only the maintainer create, move or delete tags `v*`; with the environment above, a release needs the maintainer three times: to tag, to approve the signature and to publish the draft.
- **Artifacts between jobs** go through `actions/upload-artifact` and `actions/download-artifact`, pinned in the table of [../architecture/pipeline.md](../architecture/pipeline.md#actions-and-permissions).
- **One archive.** Without notarization a disk image adds a step and nothing else: the release publishes one `Blossom-<version>.zip`, made with `ditto -c -k --keepParent` so the signature and the attributes survive, and the cask and the feed both point to it. A disk image comes back with a Developer ID, when it can be notarized and stapled.
- **Notes.** The text of a release, on GitHub, in the feed and in the dialog of Sparkle, is the section of the version in [../changelog.md](../changelog.md), and nothing else writes it. A tag without its dated section fails in `check`, before anything is built. The feed carries it as Markdown, `sparkle:format="markdown"`, which Sparkle 2.10 renders; links in a section of a release must be whole addresses, since a path relative to `documentation/` leads nowhere on GitHub or in Sparkle.
- **The feed** has one item, the release it belongs to: `sparkle:version` is `CURRENT_PROJECT_VERSION`, the number Sparkle compares, `sparkle:shortVersionString` the version, `sparkle:minimumSystemVersion` the deployment target of `project.yml`, `sparkle:hardwareRequirements` `arm64`, and the enclosure the archive of that release with its length and signature. The address of the archive is the address of the feed with `latest/download/appcast.xml` replaced by `download/v<version>/Blossom-<version>.zip`, so the two cannot name different repositories.
- **The tap.** The cask is not updated by this workflow: writing to another repository needs a token, and the job that has the token would hold a secret and write at once. The maintainer updates the version and the `sha256` of the cask by hand after publishing, from the digest GitHub shows for the archive. A fifth job, with a token of its own limited to the tap and nothing else, can do it later.
- Done when: a tag on `main` with its section in the changelog produces a draft with the archive and the feed, which the maintainer publishes; a tag on another branch, a tag whose version is not the bundle's, a tag without a dated section, a release with the marker of a key and a build whose `--selftest` fails each stop before anything is uploaded; only `sign` names the environment `release`, and it checks out nothing; and the logs show no secret. The rehearsal of a pull request passes; the tag has not been tried.

#### Apple silicon only

- `crates/bridge/xcframework.sh` builds the core for arm64 and x86_64 and joins both. `project.yml` sets `ARCHS: arm64` for the configuration Release of the whole project, so the linker takes only the arm64 slice of the static library of the core, and `lipo -archs` of the executable says `arm64` alone. The x86_64 slice stays in the xcframework: a contributor on an Intel Mac still builds and runs Blossom from source in Debug, with the Bun of that Mac as the runtime, and the release never links it.
- Sparkle comes as a framework already built for both architectures, and `codesign` seals it as it is; the check of `lipo` covers the executable of the app and the runtime, not the frameworks inside.

### Updates

- Layers: platform, application, bridge, presentation, the repository workflows.
- Built. Sparkle 2.10.1, pinned with `exactVersion` in `project.yml`, verifies each update with its own EdDSA signature, which needs no Apple account. `SUFeedURL` is `https://github.com/galfrevn/blossom/releases/latest/download/appcast.xml`, the feed of the latest published release, and `SUPublicEDKey` holds the marker `the-public-key-of-the-maintainer-goes-here` until the maintainer pastes the public half of the key.
- **Who decides.** The app reports to the core, once at launch, the signal `UpdateConditionsReported`: whether it is a release build, the key its `Info.plist` holds, and where it runs from, below. The core decides, in `UpdateConditions::refusal` in `crates/application/src/updates`: a Debug build never checks, a build whose key is the marker never checks, and an app that cannot be replaced never checks. The snapshot says `updates`: nothing until the app reported, allowed with whether to check automatically, which is the preference "Check for updates automatically", or refused with the reason. `Updater`, in `apps/macos/sources/platform/updates`, starts Sparkle only once the snapshot allows it and gives it the preference each time it changes; a refused or Debug build never starts it, so it never contacts the network.
- **The About pane** offers "Check for Updates…" while updates are allowed, and in its place, while they are refused, one sentence through the String Catalog: a development build "does not update itself", a build without the key "has no key to check updates with", and the two below for where it runs from.
- **What Sparkle asks and when.** Automatic checks follow the preference, off by default, once a day; "Check for Updates…" checks at once. Each check is one request for the feed to github.com, which redirects to its servers for release assets; Sparkle sends no profile of the system, since `SUEnableSystemProfiling` is not set. When the user accepts an update, it downloads the archive from the same release. See [../privacy.md](../privacy.md#every-connection-it-can-make).
- **A scheduled update** found while Blossom is not the active app shows its window behind the other apps without taking the keyboard; found within seconds of launch, Sparkle brings it to the front. Sparkle logs once that a background app should use gentle reminders, a badge or a toast of its own; Blossom has none yet.
- The private key is the maintainer's. It lives in the secrets of the environment `release`, in the Keychain of their Mac, and nowhere else; never in the repository, a log or a build artifact.
- An app signed ad hoc has a designated requirement that is the hash of its own code, so no two builds share one. Sparkle 2.10.1 installs an update that passes either the EdDSA signature against the old app's key or the old app's designated requirement, and refuses one that passes EdDSA only when its code signature is invalid; ad hoc, only EdDSA can pass, and that is enough. Read in its source and checked with `codesign --verify -R` on two builds, not with Sparkle itself, so it is still confirmed with the first two releases, before the feed is announced. A self-signed certificate would let its holder pass the second check without the EdDSA key and keeps no token across updates; see [signin.md](signin.md#the-keychain-of-an-ad-hoc-build). Releases stay ad hoc.
- Installed with Homebrew, the app updates itself too, and the cask says `auto_updates true`, so `brew upgrade` leaves it to Sparkle unless asked with `--greedy`. One way of updating for everyone keeps one path to test, and Sparkle checks a signature that only the maintainer can make, where the cask checks a sum written in the tap. Homebrew then lists an older version than the one that runs until the cask is updated, which is how it treats every app that updates itself.
- Done when: a build of one version finds, verifies and installs the next from the feed; a build with a wrong signature is refused; with automatic checks off, nothing contacts the network. Tested: the rule of the core, the facts of the platform and the About pane in a window; the rest waits for two releases.

### Where the app runs from

- Layers: platform, application, presentation.
- An app that macOS has not seen moved by the user, opened while it still carries the quarantine of its download, runs from a random read-only copy, App Translocation. An app opened from a disk image runs from a read-only volume. An app in a folder the user cannot write cannot be replaced either. In all three, Sparkle can find an update and then cannot put it in place.
- Built. **The facts come from the platform**, `ApplicationPlace` in `apps/macos/sources/platform/updates/place.swift`, which knows the bundle and the file system and decides nothing: whether the path of the bundle has a folder `AppTranslocation`, whether its volume is mounted read only, the flag `MNT_RDONLY` of `statfs`, and whether the user may write the folder that holds it.
- The specification first named `volumeIsReadOnlyKey` of the URL of the bundle. Tried in December 2026 on macOS 26.3: it says true for a disk image mounted read only, as `statfs` does, and false for the sealed volume of the system, which `statfs` and `mount` report read only. `statfs` is the one that tells both.
- **The rule lives in the core**: with any of the three, updates cannot be installed from there. The state says so with the reason, and the About pane neither checks nor offers an update; it says, instead of the button: "Blossom cannot update itself from where it is. Move it to the Applications folder, open it from there, and check again." For a folder the user cannot write: "Blossom cannot update itself in this folder. Move it to a folder you can change, such as Applications." Automatic checks stay off while it holds, so nothing contacts the network for an update that could not be installed.
- **Under Homebrew it matters less**: `brew install` puts the app in `/Applications`, which the user can write. Whether a cask install still runs translocated at its first launch, before the approval of Privacy and Security clears the quarantine, is to be checked by hand with the first release; the rule above covers it either way.
- Done when: a test of the reducer shows each of the three facts turning updates off with its reason, `crates/application/src/updates/tests.rs`; a test of the platform reads each fact from a real folder, `apps/macos/tests/place.swift`; a test mounts the About pane in a window and clicks down its trailing edge, `apps/macos/tests/about.swift`; by hand, the app opened from the archive in Downloads shows the sentence, and the same app moved to Applications offers to check.

### A Homebrew tap

- Layers: a separate repository for the tap, `galfrevn/homebrew-blossom`, which the maintainer creates.
- `brew install galfrevn/blossom/blossom` installs the release build into `/Applications`. The cask names the archive of the release by its version and its `sha256`, says `depends_on arch: :arm64` and `depends_on macos: ">= :sonoma"`, the deployment target of `project.yml`, and `auto_updates true`, and its caveats say, first, that macOS will block the first launch and where to allow it, and then that `brew uninstall` removes only the app.
- **Taking everything out.** `brew uninstall --zap` runs the `zap` of the cask. An uninstall mode of the app itself, `Blossom --uninstall`, says what it will remove before it removes it; see [../decisions/removal.md](../decisions/removal.md). The caveats point to it, and the `zap` stays a list of paths Homebrew moves to the Trash, kept short and owned by Blossom alone: never the files of the tools whose hooks Blossom wrote, which only the app knows how to edit. The folder of its data holds the backups `--uninstall` keeps on purpose, so the `zap` trashes it rather than deleting it: they stay in the Trash until it is emptied. The other three paths are what Sparkle and the system write for the bundle identifier, `dev.blossom.macos`: its defaults, where Sparkle keeps the time of its last check, the cache it downloads updates into, and the storage of its web requests.
- The cask, `Casks/blossom.rb` in the tap, ready to paste once the first release is published, with the version and the sum of that release:

```ruby
cask "blossom" do
  version "0.1.0"
  sha256 "the sha256 of Blossom-0.1.0.zip, from the release"

  url "https://github.com/galfrevn/blossom/releases/download/v#{version}/Blossom-#{version}.zip"
  name "Blossom"
  desc "Control center for AI coding agents in the notch"
  homepage "https://github.com/galfrevn/blossom"

  auto_updates true
  depends_on arch: :arm64
  depends_on macos: ">= :sonoma"

  app "Blossom.app"

  uninstall quit: "dev.blossom.macos"

  zap trash: [
    "~/Library/Application Support/Blossom",
    "~/Library/Caches/dev.blossom.macos",
    "~/Library/HTTPStorages/dev.blossom.macos",
    "~/Library/Preferences/dev.blossom.macos.plist",
  ]

  caveats <<~EOS
    Blossom is signed ad hoc and not notarized, so macOS blocks its first launch.
    Open Blossom once, then go to System Settings > Privacy & Security, find the
    message about Blossom under Security, click Open Anyway and confirm.

    brew uninstall removes only the app. To take out the hooks Blossom wrote into
    the configuration of your agents, its data and its tokens, quit Blossom and run
    this before uninstalling:
      /Applications/Blossom.app/Contents/MacOS/Blossom --uninstall
  EOS
end
```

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
- Built: [../installation.md](../installation.md) gives the three ways in, the tap, the download and building from source, with the approval step first, the exact place in System Settings and why it is needed, then updating and removing. The README points to it.
- Done when: someone who never used Blossom gets from the README to a tile in the notch without help.

## What only the maintainer does

In order. The first four happen once, before the first tag; the commands run from the root of a clean checkout of `main` with `gh` signed in as the maintainer.

1. **Make the key of Sparkle.** Build once, `bun run build`, so Xcode fetches Sparkle 2.10.1, whose tools land in `apps/macos/build/SourcePackages/artifacts/sparkle/Sparkle/bin`. Then:

   ```sh
   tools=apps/macos/build/SourcePackages/artifacts/sparkle/Sparkle/bin
   "$tools/generate_keys" --account blossom
   "$tools/generate_keys" --account blossom -x ~/Documents/blossom-sparkle.key
   ```

   The first command keeps the private key in the login Keychain and prints the public half; the second writes the private key to a file for the secret below, outside the repository. Keep a copy in a password manager: a lost key means every installed Blossom can never update again.
2. **Paste the public half.** In `apps/macos/project.yml`, replace `the-public-key-of-the-maintainer-goes-here` in `SUPublicEDKey` with the 44 characters `generate_keys` printed, and merge it in a pull request. From then on a release build checks for updates; `check` fails on the marker until this is done, and on the marker of `keys.rs` until the catalog is set up, see [catalog.md](catalog.md#what-only-the-maintainer-does).
3. **Create the environment `release` and its secret.** The maintainer is its one reviewer, may approve their own run, and only tags `v*` may deploy to it:

   ```sh
   maintainer=$(gh api user --jq .id)
   gh api --method PUT repos/galfrevn/blossom/environments/release --input - <<EOF
   {"reviewers":[{"type":"User","id":$maintainer}],"prevent_self_review":false,"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}
   EOF
   gh api --method POST repos/galfrevn/blossom/environments/release/deployment-branch-policies -f name='v*' -f type=tag
   gh secret set SPARKLE_PRIVATE_KEY --env release --repo galfrevn/blossom < ~/Documents/blossom-sparkle.key
   rm -P ~/Documents/blossom-sparkle.key
   ```
4. **Keep tags `v*` to the maintainer.** A ruleset lets only administrators of the repository create, move or delete them:

   ```sh
   gh api --method POST repos/galfrevn/blossom/rulesets --input - <<'EOF'
   {"name":"release tags","target":"tag","enforcement":"active","conditions":{"ref_name":{"include":["refs/tags/v*"],"exclude":[]}},"rules":[{"type":"creation"},{"type":"update"},{"type":"deletion"}],"bypass_actors":[{"actor_id":5,"actor_type":"RepositoryRole","bypass_mode":"always"}]}
   EOF
   ```

   `actor_id` 5 is the role Admin.
5. **Create the tap.** `gh repo create galfrevn/homebrew-blossom --public --description "Homebrew tap of Blossom"`, then in a clone of it, `Casks/blossom.rb` with the text under "A Homebrew tap", committed after step 6 fills in the version and the sum.
6. **Make a release.**
   1. In one pull request: raise `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` in `apps/macos/project.yml`, `0.1.0` and `1` for the first; in [../changelog.md](../changelog.md), rename `## [Unreleased]` to `## [0.1.0] - YYYY-MM-DD` with the day of the tag, rewrite its links as whole addresses, add an empty `## [Unreleased]` above it, and at the end set `[Unreleased]: https://github.com/galfrevn/blossom/compare/v0.1.0...HEAD` and add `[0.1.0]: https://github.com/galfrevn/blossom/releases/tag/v0.1.0`. Its rehearsal must pass.
   2. Tag the merge commit: `git switch main && git pull --ff-only && git tag -a v0.1.0 -m "Blossom 0.1.0" && git push origin v0.1.0`.
   3. Follow it with `gh run watch --repo galfrevn/blossom`. When `check` and `build` pass, `sign` waits: approve it in the run on GitHub, Review deployments, `release`.
   4. Check the draft: `gh release download v0.1.0 --repo galfrevn/blossom --dir ~/Downloads/blossom-0.1.0`, open the app from there and allow it, and go through "Release builds", "Where the app runs from" and step 25 of [checks.md](checks.md).
   5. Publish it: `gh release edit v0.1.0 --repo galfrevn/blossom --draft=false --latest`. `curl -sL https://github.com/galfrevn/blossom/releases/latest/download/appcast.xml` now shows its item.
   6. Update the cask: in the tap, set `version` and `sha256`, the digest GitHub shows for the archive, `gh release view v0.1.0 --repo galfrevn/blossom --json assets --jq '.assets[] | select(.name == "Blossom-0.1.0.zip") | .digest'` without its `sha256:`. Then `brew audit --cask galfrevn/blossom/blossom` and `brew install galfrevn/blossom/blossom` on a Mac without Blossom, and push.
7. **Every later release** is step 6 with the next version, and `CURRENT_PROJECT_VERSION` one higher.

## Known only after the first release

- That the four jobs pass on a real tag, that the environment holds `sign` until approved, and that the logs show no secret.
- Whether `sign_update` of the archive of Sparkle runs on the runner, and whether `gh release download` reads back a draft.
- Whether Sparkle installs an update between two builds signed ad hoc, or refuses it on the code signature.
- Whether an app installed by the cask runs translocated at its first launch.
- Which status the login items report for an app signed ad hoc, and the checks of "Release builds" above.

## Decisions of the maintainer

The maintainer answered the open questions of this phase in December 2026. Each row is a decision, not a guess; what it rejected is beside it.

| Question | Decision | Rejected |
|---|---|---|
| Where is the tap? | `galfrevn/homebrew-blossom`, installed with `brew install galfrevn/blossom/blossom`. | Another name, which every installation instruction would carry. |
| Which version numbers? | `0.1.0` and up, and `CURRENT_PROJECT_VERSION` grows with every release, since Sparkle compares it. | Dates. |
| Does an install from Homebrew update itself? | Yes, with Sparkle, and the cask says `auto_updates true`. | Only `brew upgrade`, a second path to test with a cask that lags behind the app. |
| Where is the feed? | One file of the latest release, `releases/latest/download/appcast.xml`. | A file in the repository; GitHub Pages. |
| Who updates the cask? | The maintainer, by hand, for the first releases. | A fifth job with a token of the tap, a second secret. |
| Must a release carry the real key of the catalog? | Yes: `check` fails on the marker of `keys.rs`, while `--selftest` still allows it so that builds of `main` pass. | Releasing with a catalog that can never be trusted. |
| Prereleases? | No: the shape of the tag refuses them. | A channel of betas, which Sparkle and the cask would each need too. |
| One archive or a disk image? | One `.zip`. | A disk image without notarization, a step without trust. |
| Who may push a tag `v*` and approve the signature? | Only the maintainer, through a ruleset of tags and the environment `release`. | Anyone with write access. |
| Which runner and Xcode? | Pinned, and the same CI builds with: `macos-26` and Xcode 26.5. | `macos-latest` and the default Xcode, which move without a change here. |
| Which Sparkle, and where does `sign_update` come from? | Sparkle with `exactVersion` in `project.yml`, 2.10.1, and `sign_update` from the archive of that same release on GitHub, checked by its SHA-256 in the workflow. | A range such as `from: 2.6.0`, which can link one version and sign with the tools of another. |
| When are the key and the environment made? | By the maintainer, before the first tag. | Any key or environment made by someone else. |
| Who publishes? | The maintainer, after checking the draft the workflow leaves. | The workflow publishing by itself once its own checks pass. |
