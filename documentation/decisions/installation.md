# Plugins are files in one folder, off until the user turns them on

**Status:** accepted

## Context

A plugin has to come from somewhere, and the core has to know which ones to run without the app deciding. A module is code somebody else wrote: reading its name already means running it. Each choice below is the most conservative option. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

Plugins live in one folder, `plugins`, next to the configuration file. A plugin is one file, `<identifier>.wasm`, and the identifier is lowercase words joined by hyphens. The core lists the folder when it starts, keeps the plugins in the notch state, and stores which ones are on in the configuration file under `plugins`.

- **Off by default.** A module the host finds in the folder is listed and off. Only a module the user adds through Blossom starts on, because picking the file is the user saying so.
- **Described even when off.** Every module in the folder has its `describe` run once per start, so the list can show a name and what the plugin contributes. That run has no host function, and a limit on its time, its work, its memory and the size of what it returns.
- **Inspected before it is compiled.** The runtime compiles a module before any of its limits apply, and a compiler cannot be interrupted. So the host first reads the module itself and refuses what is costly to compile or runs before a call: a start function, tables without a small maximum, functions that are large, have many locals or parameters, keep many values on their stack, nest deep, branch often, work on their tables or return several values. Compiling takes one function at a time, so its memory does not grow with the cores of the machine. The limits fit a plugin built without optimization several times over.
- **One module at a time.** One thread describes the modules of the folder and adds the files the user picks, and the folder gives it 64 at most. A module that passes the inspection and still takes long is reported as failed after 30 seconds, and the thread waits for it before the next.
- **Checked before it is copied.** Adding a file reads it, describes it inside the same limits and only then copies those same bytes into the folder. A file that fails never reaches the folder; the state keeps why until the next file.
- **Adding over a plugin replaces it and starts its settings again.** What the user granted the old module is not handed to the new one.
- **Removing deletes the module and keeps the settings.** The module leaves the folder. What the user typed into its settings stays in the configuration file, with the plugin off; what it was granted, the folders chosen for it and its tokens go, the tokens from the Keychain too. Adding it again, from a file or from the catalog, brings back those settings, as far as the new module still declares them, and the plugin arrives off and granted nothing, so the user turns it on and grants it again. See the provisional decisions of the roadmap.
- **A name cannot leave the folder.** The host builds the path of a module from an identifier only after checking it is one, so `../configuration` names no file. It skips links, and it writes a new module to a file it creates itself and renames.
- **Settings follow the name in the folder.** A plugin that is no longer in the folder when it is listed keeps its settings as a removed one does, off and with its grants, folders and tokens gone. A file that takes the place of a plugin while Blossom is closed takes its settings too: the folder is trusted like the configuration file next to it, which says the same things.
- **The folder is not watched.** A file put there by hand shows up at the next start.
- **Failures are kinds, not sentences.** The core says which of eight things went wrong and the app words it, so the text goes through the String Catalog; the eighth, a module of the catalog that is not its entry, came with [catalog.md](catalog.md). Five kinds carry a detail in English for the author, flattened to one plain line; part of a detail may be text the module wrote, so the app shows it as what the plugin said.
- **Threads, as before.** A call that the host is told to make never reports on the thread that asked, so the notch may ask while it works. [threads.md](threads.md) stands.

## Consequences

- A new file that lands in the folder by any other way does nothing until the user turns it on, and can do nothing but compute until a permission exists and is granted.
- Starting Blossom compiles and runs a little code of every installed plugin, on or off, one after another. The limits bound each: the inspection for compiling, then two seconds and about 32 MiB for the call.
- Compiling happens inside Blossom and cannot be stopped once it starts. A module built to pass the inspection and still compile slowly costs its time once per start and delays the plugins after it, and nothing else. Describing in a separate process that can be killed would close that for good; it is a known gap in the roadmap.
- A plugin whose module uses a feature past the second version of WebAssembly does not load, even where the runtime could run it.
- Updating a plugin is adding it again, and the user grants again.
- A user who edits the configuration file by hand can turn a plugin on. So can any process that runs as the user; the file is the user's, like the rest of the configuration.
- The user is not told when a module could not be deleted.
- Rejected: turning on whatever is in the folder, which would run a contribution of a file the user never chose.
- Rejected: reading the name of a plugin from the configuration file instead of asking the module, which would show a name the module never said.
- Rejected: copying first and describing after, which leaves a broken file behind.
- Rejected: watching the folder, which needs a dependency or a timer and makes a dropped file act without a restart.
- Rejected: a folder per plugin with a manifest file next to the module. One file is one thing to add and remove, and the module already describes itself.
