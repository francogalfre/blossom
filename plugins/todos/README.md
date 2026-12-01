# Todos

A Blossom plugin that counts the `TODO` and `FIXME` marks in a folder you choose and lists the first ones.

| Contribution | What it shows |
|---|---|
| Indicator | `Todos` and how many marks it found, with `+` when it stopped at one of its limits; or why it cannot look: `Choose a folder`, `No folder` when the folder chosen is gone, `Too many files`, `Unreadable` |
| Panel | How many marks in how many text files, and the first 20 marks, the files of a folder before its subfolders, each with its file, its line and the text of that line |

It has no command: the panel looks again each time it opens, and the indicator each time peek asks for it.

## What it reads

It asks for one folder you choose, `Folder`, and nothing else. In the Plugins pane of settings, press "Choose…" under Todos and pick the folder: that choice is the grant, and until you make it the chip says `Choose a folder`. Blossom keeps the folder the path you picked leads to, inside your home folder, and the plugin can list and read only inside it. "Forget" takes it back.

It lists that folder and the folders under it, and reads the text files it finds. A mark is the word `TODO` or `FIXME` in capitals, not part of a longer word; a line counts once.

It leaves out:

- files and folders whose name starts with a dot, such as `.env` and `.git`, and the folders of dependencies and builds: `node_modules`, `target`, `build`, `dist`, `out`, `vendor`, `Pods`, `DerivedData`, `coverage`, `venv` and `__pycache__`;
- links, which it never follows inside the folder, and files that are not UTF-8 text.

It stops at its limits, so one look stays well inside the two seconds a call has: 1 000 folders, 20 000 entries listed, 2 000 files opened, 8 MiB opened in all, text or not, 256 KiB for one file, and 12 folders deep. A file past 256 KiB is skipped and the count gets its `+`. On this repository, which it reads whole within those limits, one look took under 0.2 seconds in a test build of the host.

A file name and the text of a line are shown in printable ASCII only, every other character a space, so a file written to hide or reorder text cannot reach the notch.

## Build, test and install

```sh
cargo build --package blossom-todos --target wasm32-unknown-unknown --release
cargo test --package blossom-todos
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system, including files that try to escape the folder, hide text, or exhaust its limits.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_todos.wasm`.
