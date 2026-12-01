# Outdated

A Blossom plugin that counts how many direct dependencies of a project you choose have a newer major version published on npm. It reads one file on the Mac and asks one public server, with no credential.

| Contribution | What it shows |
|---|---|
| Indicator | `Outdated` and how many dependencies are a major version behind, such as `2 outdated`, with `+` while some are left to compare; `7 direct, needs the network` with files only; `7 direct, none to compare` when no name may be sent; or `Not granted`, `No package.json`, `Too large`, `Unreadable` |
| Panel | The dependencies a major version behind, the 20 first, each with the range it wants and the latest version; chips with how many are left to compare, are unknown to npm or not sent to it, and whether npm limited or did not answer; and a button to compare again |
| Command | `Check again`, which forgets what npm said and compares again |

## What it reads

It asks to read one file, `~/.config/blossom/outdated/package.json`, and nothing else. It asks for a fixed file rather than a folder you choose, which would grant every file of the project, so you choose the project by putting a link there:

```sh
mkdir -p ~/.config/blossom
ln -s ~/code/my-project ~/.config/blossom/outdated
```

Then turn on its files in the Plugins pane of settings. The grant names that one file, not the folder: the plugin can read no other file of the project, a `.env` neither. Of `package.json` it keeps only the names and the ranges of `dependencies` and `devDependencies`; a name in both counts once, with the range of `dependencies`. Not `peerDependencies`, `optionalDependencies` or anything else. A file with a range that is not a string is `Unreadable`, and one with more than 1 000 of either is `Too large`, so a file built to fill the memory of the plugin is refused before it does. With files only it counts them and says it needs the network.

Blossom follows a link at a granted path or above it: the link you put at `~/.config/blossom/outdated`, and also a `package.json` that is itself a link, which is read where it leads, wherever that is. The grant is what the path leads to; the plugin can still read only that one file.

## What it sends, and to whom

It asks for the network with one host, `registry.npmjs.org`, and names it under `sends` in its manifest, since the names it sends come from the file it reads; it never posts. The Plugins pane says that it could send what it reads to that host, and "Sends data to registry.npmjs.org". What it sends is exactly this, and nothing else:

- one `GET https://registry.npmjs.org/<name>/latest` for each name it compares, with `accept: application/json` as its only header of its own; Blossom adds those every request has, such as its user agent, `blossom-plugin`;
- a name is compared only when it is a plain name with no scope: lowercase letters, digits, `-`, `.` and `_`, starting with a letter or a digit, 214 characters at most. A name with a scope, `@company/internal`, is the usual form of a private package, so it is never sent. An unscoped name is sent whether or not it is public: a project that installs packages of its own under unscoped names from a private registry, or that names a package of its own workspace with a plain version range, tells npm those names, so do not turn on its network for such a project;
- and only when its range is one plain version of 32 characters at most: a number first, after `^`, `~`, `=` or `v`, followed by a dot or by nothing, and only letters, digits, `.`, `-`, `+` and `*`, such as `^18.3.1` or `5.x`. A range that names a file, an archive, a folder, a workspace, a repository, an alias, a tag such as `latest`, a lower bound, or that joins several versions, is never sent: `file:`, `link:`, `workspace:`, `github:`, `npm:`, `1.0.0.tgz`, `latest`, `>=2`, `>=1 <3`, `1 || 2`.

It never sends the content of the file, the name or the version of the project, a range, a path, or anything of another file. npm sees the address of the Mac, the user agent of Blossom, `blossom-plugin`, and the names it is asked for, as for any request.

It compares three names at most in one call, the first ones in the order of their names that it has not compared yet: each request opens its own connection, about half a second, and three fit in the time of a call. It remembers what npm answered while its module stays loaded, so a project of 40 dependencies is compared over 14 looks, and after that it asks npm nothing more until `Check again`, or until its module is loaded again: after it is turned off and on, granted again, or after a failed call. A 429 of npm stops the call at once and shows `Rate limited`; another status than 200 or 404, or a request that fails, stops it too and shows `npm did not answer`, which includes a request that ran out of the time of its call. Either way the name is asked again at the next look, never in the same one, and nothing is asked between looks.

A dependency is a major version behind when the first number of the latest version npm gives is larger than the first number of its range: `^18.3.1` against `19.3.1`. So a change from `0.4` to `0.5` is not counted.

What npm answers is kept only as the version of `version`, when it is one plain version, letters, digits, `.`, `-` and `+`, of 32 characters at most; another one is unknown to npm, never cut or cleaned. An answer that is not JSON with a `version` that is one plain version, an answer past 1 MiB, and a 404, a package npm does not have, count as unknown to npm. The range shown in the panel comes from your file and passes the same way, and the name, already plain, is cut to 128 characters.

## Build, test and install

```sh
cargo build --package blossom-outdated --target wasm32-unknown-unknown --release
cargo test --package blossom-outdated
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system and recorded answers, and never reach the network. `fixtures/react.json`, `fixtures/typescript.json` and `fixtures/zod.json` were read once from `https://registry.npmjs.org/<name>/latest` with `curl`, without credentials, on 1 December 2026, laid out by the formatter of the repository, and with the `email` fields of their maintainers taken out. `fixtures/project.json` is written by hand. The hostile files and answers are written inside the tests: names that would change an address, ranges that hide text or name an archive, versions with escapes, answers broken, past 1 MiB, of the wrong shape, down, limited or hanging, and a `package.json` missing, broken, binary, past 1 MiB, a folder, a link, with ranges that are not strings, with 1 001 dependencies, lists 1 000 deep or near 1 MiB wide under a key it skips, and near 1 MiB of names, built to fill memory.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_outdated.wasm`, then turn on its files, and its network if you want the comparison.

## Trying it by hand

1. Link a project with a `package.json`: `ln -s ~/code/my-project ~/.config/blossom/outdated`.
2. Add the plugin and hover the ear: the chip says `Outdated` and `Not granted`.
3. Turn on its files, open "Open its panel" from the command bar: it says how many direct dependencies there are and to turn on the network.
4. Turn on its network and pick `Check again`: the panel lists the dependencies a major version behind; compare with `bun outdated` or `npm outdated` in the project, whose `Latest` column should agree for those.
5. Check that the settings pane names the one file and the one host, says the plugin could send what it reads to it, and reads "Sends data to registry.npmjs.org".
