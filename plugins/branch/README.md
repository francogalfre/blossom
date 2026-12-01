# Branch

A Blossom plugin that shows the branch of a repository you choose, read from its git metadata. It runs nothing: it reads `.git/HEAD`, and `.git` when it must.

| Contribution | What it shows |
|---|---|
| Indicator | `Branch` and the name of the branch, `Detached at` and a short commit, or why it cannot say: `Choose a repository`, `No repository`, `Linked worktree or submodule`, `Unreadable` |

It has no panel and no command.

## What it reads

It asks for one folder you choose, `Repository`, and nothing else. In the Plugins pane of settings, press "Choose…" under Branch and pick the repository: that choice is the grant, and until you make it the chip says `Choose a repository`. Blossom keeps the folder the path you picked leads to, inside your home folder, and the plugin can read only inside it. That grant covers every file of the repository, a `.env` too; the plugin reads only the two files below, and it has no network, so nothing it reads leaves the Mac. To choose another repository, press "Choose…" again; to stop it, press "Forget".

Of that folder it reads `.git/HEAD`, and `.git` when `HEAD` cannot be read, to tell a linked worktree from a folder that is not a repository. A worktree made with `git worktree add` keeps its `HEAD` inside the main repository, outside the folder granted, so it shows `Linked worktree or submodule`, as does a submodule. A name is shown in printable ASCII only, every other character a space, cut to 32 characters, so a `HEAD` written to hide or reorder text cannot reach the notch. A `HEAD` that is a link out of the folder is not followed: like a repository that is gone or a missing `HEAD`, it shows `No repository`, since the host answers all three the same.

## Build, test and install

```sh
cargo build --package blossom-branch --target wasm32-unknown-unknown --release
cargo test --package blossom-branch
```

The tests load the plugin through the real host with a home folder they make under the temporary folder of the system.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_branch.wasm`.
