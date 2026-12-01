# Manifest

A Blossom plugin that says what kind of project a folder you choose is, with its name and its version, read from its manifest.

| Contribution | What it shows |
|---|---|
| Indicator | The kind, `Node`, `Rust` or `Python`, and the name and the version, such as `notes 2.4.1`; or `Manifest` and why it cannot say: `Not granted`, `No manifest`, `Too large`, `Unreadable` |

It has no panel and no command.

## What it reads

It asks to read three files, and nothing else:

- `~/.config/blossom/manifest/package.json`
- `~/.config/blossom/manifest/Cargo.toml`
- `~/.config/blossom/manifest/pyproject.toml`

It asks for fixed files rather than a folder you choose, which would grant every file of the project, so you choose the project by putting a link there:

```sh
mkdir -p ~/.config/blossom
ln -s ~/code/my-project ~/.config/blossom/manifest
```

Then turn on its files in the Plugins pane of settings. The grant names the three files, not the folder, so the plugin can read no other file of the project, a `.env` neither. It has no network: nothing it reads leaves the Mac.

It reads the first of the three that exists, in that order, and keeps of it only:

- `package.json`: `name` and `version`;
- `Cargo.toml`: `name` and `version` of `[package]`; for a workspace with no package, `workspace` and the `version` of `[workspace.package]`;
- `pyproject.toml`: `name` and `version` of `[project]`, or else of `[tool.poetry]`.

A version inherited, such as `version.workspace = true`, is taken from `[workspace.package]` when the same file has it and left out otherwise, and a dynamic one is left out; a manifest with no name shows `Unnamed`. It reads TOML with a few lines of its own, only quoted strings on one line, which is what a name and a version are; an escape such as `\u00e9` is not decoded.

The name and the version are shown in printable ASCII only, every other character a space, in 32 characters: a version longer than 15 characters, or with a space once made plain, is left out rather than shown as another, and the name is cut to the room the version leaves, so a manifest written to hide or reorder text cannot reach the notch. A `package.json` that is broken JSON or whose name or version is not a string, a manifest that is not text or not a file, shows `Unreadable`, and one past 1 MiB `Too large`.

Blossom follows a link at a granted path or above it: the link you put at `~/.config/blossom/manifest`, and also a manifest that is itself a link, which is read where it leads, wherever that is; a manifest that is a link to a folder grants that folder, though the plugin reads nothing in it. Only the name and the version are shown, and only in the notch.

## Build, test and install

```sh
cargo build --package blossom-manifest --target wasm32-unknown-unknown --release
cargo test --package blossom-manifest
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system. The manifests in `fixtures` are written by hand, as are the hostile ones inside the tests.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_manifest.wasm`, then turn on its files.

## Trying it by hand

1. Link a project: `ln -s ~/code/my-project ~/.config/blossom/manifest`.
2. Add the plugin and hover the ear: the chip says `Manifest` and `Not granted`.
3. Turn on its files and hover again: the chip says the kind, the name and the version of the project.
4. Point the link at a folder with no manifest: `No manifest`. Remove the link: `No manifest`.
