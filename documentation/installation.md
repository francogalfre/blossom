# Installing Blossom

Blossom runs on a Mac with Apple silicon and macOS 14 or later.

## Before you start: the first launch

Blossom is signed ad hoc and is not notarized: its maintainer has no paid Apple Developer account; see [decisions/signing.md](decisions/signing.md). macOS therefore blocks the first launch of a Blossom you downloaded, with Homebrew too, and says it cannot check the app for malicious software. You allow it once:

1. Open Blossom. macOS refuses and offers Done or Move to Trash: choose Done.
2. Open System Settings > Privacy & Security and scroll to Security. A line says Blossom was blocked; click Open Anyway.
3. Confirm with your password or Touch ID, and choose Open.

From then on Blossom opens like any app. Updates do not ask again.

## With Homebrew

```sh
brew install galfrevn/blossom/blossom
```

This puts Blossom in the Applications folder. Open it from there and allow it as above. The tap is `galfrevn/homebrew-blossom`; Homebrew adds it by itself.

## From the release

Download `Blossom-<version>.zip` from the [latest release](https://github.com/galfrevn/blossom/releases/latest) and open it: Finder unpacks `Blossom.app`. Move it to the Applications folder before you open it, then allow it as above.

Opened from Downloads, Blossom runs from a read-only copy macOS makes of a downloaded app, and it cannot update itself there; the About pane of its settings says so and asks you to move it.

## From the source

See "Try it" in the [README](../README.md). A build from source is a development build, named Blossom Development, which needs no approval and never updates itself.

## Updating

Blossom updates itself with [Sparkle](https://sparkle-project.org), installed with Homebrew too. In Settings > About, "Check for Updates…" looks for a new version at once, and "Check for updates automatically", off until you turn it on, looks once a day. Each update is checked against a signature only the maintainer can make before it is installed. What a check sends, and to whom, is in [privacy.md](privacy.md#every-connection-it-can-make).

Homebrew leaves Blossom to update itself: `brew upgrade` skips it, and `brew upgrade --greedy` replaces it with the version of the tap, which can be older than the one Sparkle installed.

## Removing it

Quit Blossom, then let it take out what it put on the Mac, the hooks in the configuration of your agents included, and move itself to the Trash:

```sh
/Applications/Blossom.app/Contents/MacOS/Blossom --uninstall
```

It lists everything first and removes nothing until you type `yes`; see [privacy.md](privacy.md#removing-it). Then, if you installed it with Homebrew:

```sh
brew uninstall --zap galfrevn/blossom/blossom
```

`--zap` also moves the folder of Blossom's data, with the backups `--uninstall` keeps, and what Sparkle wrote, to the Trash. `brew uninstall` alone removes only the app.
