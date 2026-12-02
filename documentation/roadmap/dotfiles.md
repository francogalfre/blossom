# Configuration in dotfiles

## Goal

Someone who keeps their settings in a repository of dotfiles keeps Blossom's there too, and a second Mac that reads it gets the same preferences without the trust, the tokens or the connections of the first.

## Where the file is

- `~/Library/Application Support/Blossom/configuration.json`, or the file `BLOSSOM_CONFIGURATION` names.
- `BLOSSOM_CONFIGURATION` moves the whole folder of Blossom's data, not only the file: `plugins/`, the adapters installed from the catalog in `adapters/`, `state.json`, and the folder adapters start in are all next to the file it names. An app opened from Finder, the Dock or at login does not see a variable of a shell, so it is meant for development.
- **The supported way is to link the file.** Put `configuration.json` in the repository and make `~/Library/Application Support/Blossom/configuration.json` a symbolic link to it. Blossom reads through the link, and writes the file the link leads to and keeps the link. Everything else stays in Application Support, because the folder is the one that holds the link, not the one it leads to.
- Until "Plugins that differ between Macs" below is built, share the file only between Macs that have the same plugins in the same versions.
- Linking the folder `Blossom` itself carries the plugins, the packages, the copies of the hooks files and the sockets into the repository. Do not.

## What travels and what does not

| Part of the configuration today | Is | On another Mac |
|---|---|---|
| `preferences` | The user's | Applies as it is |
| `plugins.<identifier>.enabled`, `grants.network`, `grants.sends`, `grants.credentialed`, `settings` | The user's | **Not safe to share today**: each Mac drops the entries of plugins it does not have and narrows the rest to what its own version asks for, and writes that back; see "Plugins that differ between Macs" below |
| `plugins.<identifier>.grants.files` | The user's, as paths | Applies; a path that does not exist reads nothing |
| `plugins.<identifier>.grants.folders` | The user's choice, an absolute path of this Mac | May name a folder that does not exist there |
| `plugins.<identifier>.credentials` | This Mac's: the hosts with a token in the Keychain of this Mac, which never synchronizes | Says a token is kept when it is not |
| `adapters`, entries with `package` | This Mac's: written when an agent was connected, which also wrote hooks into the files of the tools of this Mac | Starts an adapter whose hooks are not there; the Agents pane offers Repair |
| `adapters`, entries with `command` | The user's, but a command of this Mac | Starts it if it exists |
| `catalog` | This Mac's: the trust of the catalog | **Moved to `state.json`; never read from the configuration while `state.json` holds it** |
| `introduction` | This Mac's: the step of an introduction left halfway | **Kept in `state.json`**; an older configuration that holds it is read and the key taken out at the next write of the step |

## Built

- `state.json`, next to the configuration file, holds `catalog` and, while an introduction is shown, `introduction`. The core reads it at start, also when the configuration file is missing. When `state.json` does not hold `catalog`, the core moves the `catalog` of the configuration there at that start, or writes an empty record, and only then takes the key out of the configuration; so the configuration of a Mac that ran this version once no longer carries any trust, even before it is linked to a repository. A `catalog` in the configuration is never read while `state.json` holds one, so a configuration brought from another Mac can neither lower the sequence this Mac accepted, which would let an older index be served again, nor raise it, nor bring revocations or trusted packages of the other Mac. A configuration from before this change, copied to a Mac that never ran this version, is still migrated there as that Mac's own.
- When `state.json` cannot be written, the configuration keeps its `catalog` and the core reads it from there; when the key cannot be taken out afterwards, it stays in the configuration and is never read again, because `state.json` holds the record.
- Going back to a build from before `state.json` loses the trust of the catalog: that build reads `catalog` only from the configuration, which no longer has it, and starts from no record until the catalog is read again.
- Tests in `crates/infrastructure/src/storage/file.rs`: an older configuration is moved to `state.json` at the first load, revocations included, and taken out of the configuration; a `state.json` without `catalog` takes it from the configuration and keeps its other keys; the record lives in `state.json` and not in the configuration; a configuration with a lower or a higher sequence than `state.json` changes nothing; the record outlives a configuration that is gone; a linked configuration leaves `state.json` next to the link; a `state.json` that is not JSON is an error, as a configuration that is not is.

## Not built: the rest of the split

### Plugin tokens

- Layers: infrastructure (storage), application.
- Move `plugins.<identifier>.credentials` to `state.json`, as `credentials: { "<identifier>": ["<host>", …] }`, with the same migration as `catalog`. Keeping and deleting a token writes `state.json`.
- Done when: a configuration from another Mac never says a token is kept there; a plugin there asks for its token.
- Why not now: `save_plugins` writes the whole `plugins` key and drops what it does not know, so splitting one field out needs two writes per change of a plugin and a migration that must not lose a kept token; worth its own change with tests of each path.

### Connected agents

- Layers: infrastructure (storage), application, the Agents pane.
- Split `adapters` in two: `state.json` keeps the agents connected on this Mac, the entries with `package`, which follow hooks written there; the configuration keeps the adapters of the user's own, the entries with `command`.
- Done when: a configuration from another Mac starts no adapter of a package there until its agent is connected there.
- Why not now: the adapters are what [../decisions/configuration.md](../decisions/configuration.md) says the file lists; the mock configurations of `bun run dev` and of each adapter name adapters by `command`, and every test configuration of `adapters/*/configuration.json` would keep working only if commands stay in the configuration. It changes a decision and its documentation in many places; it needs the maintainer.

### Plugins that differ between Macs

- Layers: application (the plugin registry), infrastructure (storage).
- Today, when the plugin host lists the plugins of the folder, `PluginRegistry::record` keeps the settings of those it found and drops the others; when a plugin is described, it narrows what was granted to what that version asks for, and drops values and tokens it does not declare. The next save of the plugins writes that back. Two Macs that share the file through a link and have different plugins, or different versions of one, erase each other's entries.
- Keep the entry of a plugin that is not installed, and keep what was granted beyond what the version that runs asks for, applying only the intersection; drop an entry only when the user removes the plugin.
- Done when: a configuration shared by two Macs with different plugins keeps the entries of both after each of them starts and saves.

### Chosen folders

- Layers: a port in application, its implementation in infrastructure, the Plugins pane.
- Keep `grants.folders` in the configuration. Whether a chosen folder exists on this Mac is a question for the file system, so it goes through a port the infrastructure implements, asked when the plugins are listed; the registry shows a folder that does not exist as not chosen, with the button to choose it again.
- Done when: a folder of another Mac is never read, and the pane says it must be chosen.

### Exporting and importing

Not planned: linking the file does it. Only if someone asks for it.

## Out of scope

`XDG_CONFIG_HOME` and `~/.config`: a Mac app keeps its data in Application Support, and the link gives the same result without a second place to look.
