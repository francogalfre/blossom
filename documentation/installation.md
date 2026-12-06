# Installing Blossom

Blossom runs on a Mac with Apple silicon and macOS 14 or later.

## The first launch

Blossom is signed with the Developer ID of its maintainer and notarized by Apple; see [decisions/signing.md](decisions/signing.md). The first time you open a Blossom you downloaded, with Homebrew too, macOS says it was downloaded from the internet and asks whether to open it: choose Open. It does not ask again, and updates do not ask either.

## With Homebrew

```sh
brew install galfrevn/blossom/blossom
```

This puts Blossom in the Applications folder. Open it from there and confirm, as above. The tap is `galfrevn/homebrew-blossom`; Homebrew adds it by itself.

## From the release

Download `Blossom-<version>.zip` from the [latest release](https://github.com/galfrevn/blossom/releases/latest) and open it: Finder unpacks `Blossom.app`. Move it to the Applications folder before you open it, then confirm, as above.

Opened from Downloads, Blossom runs from a read-only copy macOS makes of a downloaded app, and it cannot update itself there; the About pane of its settings says so and asks you to move it.

## From the source

See "Try it" in the [README](../README.md). A build from source is a development build, named Blossom Development, which asks nothing at its first launch, never updates itself and keeps no token of a plugin.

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
