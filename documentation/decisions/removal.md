# Blossom removes itself from one command of its own app

**Status:** accepted

## Context

Installing Blossom leaves things in more places than its app: the hooks it wrote into the files of the tools the user connected, the folder of its data, the tokens of plugins in the Keychain and, when the user turned it on, a login item. Each adapter README said how to take its own hooks out by hand, and [../privacy.md](../privacy.md) listed the rest. Nobody should have to put that together to leave the Mac as it was.

Taking the hooks out by hand, or with a script of its own, would be a second copy of the rule of what is Blossom's in a file of a tool, which [connecting.md](connecting.md) keeps in the core. A copy can drift from it and take out a hook of the user. A script in this repository is also missing for someone who installed the app and never cloned anything.

## Decision

The app has a mode that removes it, run from a terminal:

```sh
/Applications/Blossom.app/Contents/MacOS/Blossom --uninstall
```

It opens no window and does nothing before it has said what it will do and the user typed `yes`.

1. **It refuses to run while Blossom runs**, an app with the same bundle identifier, because a running Blossom writes its configuration and listens on the sockets.
2. **It plans in the core.** `Uninstallation::plan`, in `crates/infrastructure/src/uninstallation`, is given the home folder and the folder of the data of the identity of the build, and refuses any folder that is not directly inside `~/Library/Application Support`. It lists:
   - for each tool whose file holds hooks of Blossom, that file. Which hooks are Blossom's is the rule of Disconnect, and taking them out is the code of Disconnect, with the same copy and the same atomic write. A file that names Blossom's socket but that Disconnect would leave alone, for the reasons of [connecting.md](connecting.md), is named and left as it is;
   - every entry of the folder of the data: the configuration, `state.json` with the record of the catalog and the trust of the packages installed from it, the plugins, the adapters installed from the catalog, the folders of the sockets. A link is removed as a link; what it leads to is never touched. When the folder itself is a link, nothing in it is removed.
3. **It keeps the backups** of the files of the tools, `backups` in that folder, and says where they are. `Blossom --uninstall --remove-backups` removes them too; the two may come in any order.
4. **The app adds what only macOS knows:** the number of tokens in the Keychain under the service of its identity, whether it is a login item, and the path of the app.
5. **It prints the plan and asks.** Anything but `yes` removes nothing. After `yes` it takes the hooks out, removes the entries listed, then the folder if it is left empty, deletes the tokens of its service, leaves the login items, and moves the app to the Trash. When anything else could not be removed, the app stays, so the command can run again; what was left is listed at the end, and the exit status is 1. Tokens the Keychain cannot count are still deleted.

A Debug build, which has an identity of its own, see [../contributing.md](../contributing.md), removes only its own folder, tokens and login item. The hooks of the tools and the folder `~/Library/Application Support/Blossom`, which holds their sockets and backups, belong to the installed Blossom; the plan names each file of a tool that holds hooks of Blossom, says so and leaves them. Disconnect in a Debug build takes them out.

## Consequences

- One place says how to remove Blossom, and it works for whoever installed the app, with or without a clone.
- The rule of what is Blossom's in a file of a tool stays in one place; removing and disconnecting cannot disagree.
- The plan names only what is there when it is made. Something that appears in the folder between the plan and `yes` stays.
- A configuration named by `BLOSSOM_CONFIGURATION` is not looked at: the mode removes the folder of the identity, and a file elsewhere stays, with the `state.json`, `plugins/` and `adapters/` next to it; for `bun run dev` that is `adapters/mock/local.json` and `adapters/mock/state.json`, which git ignores.
- A build without the entitlement of the data protection keychain, as every build signed ad hoc, can keep no token, so the mode counts none and has none to delete.
- A key that the template of an agent adds for its hooks to run, such as `enabled = true` in TOML, stays: this mode takes the entries out without reading the templates. See [connecting.md](connecting.md#files-in-toml-and-yaml).
- With Homebrew, run this mode first: a cask can delete folders, but it knows neither the hooks in the files of the tools nor the Keychain. The app it moves to the Trash then leaves `brew uninstall` only its own record to forget.
- Rejected: a shell script in `scripts/`, which repeats the rule of [connecting.md](connecting.md) and is missing for a user without a clone; a button in Settings, which would have to remove the app that draws it and would act from a window instead of after a plan the user read; removing the backups by default, which are the only copy of what the files of the tools held before Blossom wrote them.
