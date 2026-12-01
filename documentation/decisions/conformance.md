# Every plugin passes one battery of rules

**Status:** accepted

## Context

Each plugin of the repository was reviewed by hand, and each review found the same kinds of fault again: text read from a file or a server that made the host refuse a whole answer, a walk of a folder that a crafted tree could make spend its call, a call that ran out of time with a slow server, hidden files such as `.env` read beside the ones meant. The host stops a plugin from reaching what it was not granted, but not from being slow, from failing, from reading a hidden file inside a folder it was granted, or from sending what it read to a host it was granted. With tens or hundreds of plugins, those checks have to be made by a machine, the same way for every plugin. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

`blossom_harness::conforms(package)` loads a plugin through the real host, as its tests already do, and puts it through scenarios built only from what the plugin itself says: its manifest, the description of its package and two keys under `[package.metadata.blossom]` of its `Cargo.toml`. Every plugin calls it in one test. `blossom_harness::breaches(package)` returns what it found instead of failing.

- **Its description.** The `description` of the package is one plain line of printable ASCII, 128 characters at most. The host already checks the manifest itself.
- **No credentials.** No path the manifest asks for is, holds or lies inside a place that keeps credentials: `~/.ssh`, `~/.aws`, `~/.config/gh`, `~/Library/Keychains` and the others listed in `sdks/harness/src/conformance/credentials.rs`.
- **What it declares.** `sends` lists the hosts it sends something it read from a file to, and needs both capabilities. `hidden` lists the hidden paths it reads inside its folders, such as `.git/HEAD`. Both are empty unless the plugin says otherwise, and the README of the plugin says the same in words.
- **Without a grant.** Every contribution answers, and an indicator says something.
- **It answers.** With every scenario every answer is accepted by the host: none is refused, runs out of time, fuel or memory, or traps. The scenarios are, for files, a project, nothing at its paths, files cut in half, binary, of 1 MiB, past 2 MiB, names and text that hide or reorder, a folder past 4 096 entries, thousands of folders a hundred deep, links out of the folder, and a folder where a file was asked and a file where a folder was; for the network, answers cut in half, of 1 MiB, past 1 MiB, nested deep, that hide or reorder, binary, a rate limit, a server error, every status in turn, requests that fail, and a server that never answers in time.
- **It answers in time.** A scenario in which a call ran out of time, fuel or memory is run once more, from a module loaded again, since a machine under load can stretch the two seconds of a call; a plugin cut off both times breaks the rule. A plugin that runs out of fuel or memory does so both times.
- **Only its hosts.** It never asks a host its manifest does not list.
- **It reads only what it may.** Its answers and its requests stay the same when only hidden files in its folders, files beside the ones it asked for, files outside its manifest and credentials change.
- **It sends only what it declares.** Its requests to every host but those of `sends` stay the same when the files it may read change.

The last two compare two runs of the same scenario in which only the content of some files changed, with the same names, sizes and times, every printable ASCII character but the space turned half the printable range: a plugin has no clock and no randomness, so whatever it does differently came from those files.

A request outside its grant never reaches the network the harness gives the host, so the battery could not see one. It grants, on top of the manifest, every name of a host and every IPv4 address written in the module, whatever follows `://` in it, and every path under `~/` written in it, and fails the plugin when it asks one of them.

## Consequences

- A plugin is checked the same way, and in the same time, whoever wrote it; a review reads what the battery cannot check, listed in the guide.
- The battery cannot see a host or a path that a plugin builds while it runs and that is written nowhere in its module; the host refuses it in Blossom all the same. Nor does it see a plugin that sends something only for content its files do not hold, such as one word, or that sends what does not change between the two runs: the names, sizes and times of the files it lists, their spaces, line ends and characters outside ASCII.
- It sees what a plugin read only through what changes in its answers and its requests. A plugin that reads a hidden file and shows nothing of it passes, which is harmless.
- It runs a plugin through about twenty-five scenarios, a compile of the module each: about twenty seconds for a plugin on a laptop.
- Rejected: a hook in the host that reports every refusal, which would see a request outside the grant however it was built; it changes the host, and is the next step if the strings of a module are not enough.
- Rejected: declaring what a plugin sends in its manifest, which would change the contract; `Cargo.toml` is read only by the tests.
