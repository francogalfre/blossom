# Branch

A Blossom plugin that shows the branch of a repository you choose, read from its git metadata. It runs nothing: it reads `.git/HEAD`, and `.git` when it must.

| Contribution | What it shows |
|---|---|
| Indicator | `Branch` and the name of the branch, `Detached at` and a short commit, or why it cannot say: `Not granted`, `No repository`, `Linked worktree or submodule`, `Unreadable` |

It has no panel and no command.

## What it reads

It asks to read files under one path, `~/.config/blossom/branch`, and nothing else. A plugin cannot pick a folder, so you choose the repository by putting a link there:

```sh
mkdir -p ~/.config/blossom
ln -s ~/code/my-repository ~/.config/blossom/branch
```

Then turn on its files in the Plugins pane of settings. Blossom follows the link, and the plugin can read only inside the folder it leads to. That grant covers every file of the repository, a `.env` too; the plugin reads only the two above, and it has no network, so nothing it reads leaves the Mac. To choose another repository, point the link elsewhere; to stop it, turn its files off.

Of that folder it reads `.git/HEAD`, and `.git` when `HEAD` cannot be read, to tell a linked worktree from a folder that is not a repository. A worktree made with `git worktree add` keeps its `HEAD` inside the main repository, outside the folder granted, so it shows `Linked worktree or submodule`, as does a submodule. A name is shown in printable ASCII only, every other character a space, cut to 32 characters, so a `HEAD` written to hide or reorder text cannot reach the notch. A `HEAD` that is a link out of the folder is not followed: like a missing link or a missing `HEAD`, it shows `No repository`, since the host answers all three the same.

## Build, test and install

```sh
cargo build --package blossom-branch --target wasm32-unknown-unknown --release
cargo test --package blossom-branch
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_branch.wasm`.
