# Blossom runs `git` only from a fixed place, with a fixed environment, and lets no repository run a program

**Status:** accepted. Provisional, for the maintainer to confirm: see "What a session changed" in [Provisional decisions](../roadmap/README.md#provisional-decisions). The first command is the reading of [changes.md](changes.md); every other piece of Blossom that runs `git` follows the common rules below and adds its commands here.

## Context

Until now Blossom read a few files of `.git` by hand to name a repository and its branch, and ran no `git`, see [names.md](names.md). Counting the lines a session added and removed needs `git` itself: the index, the attributes, the conversions of line ends and the objects of the repository are what `git` knows and Blossom does not.

A repository is content Blossom does not trust. A clone the user never opened, a folder an agent wrote into, or a checkout with a hostile `.git/config` can make `git` run programs of its choosing while it only reads: `core.fsmonitor` runs a program on every `status`; `diff.external` and `diff.<driver>.command` run one for every diff; `diff.<driver>.textconv` runs one on the content of a file; the `clean`, `smudge` and `process` filters of `filter.<driver>`, chosen by `.gitattributes`, run one whenever `git` hashes a file of the worktree, which `status` and `diff` do for a file whose time changed; `core.pager` and `pager.<command>` run one when the output goes to a terminal; hooks run on commands that write, and `post-index-change` whenever the index is written; `core.sshCommand` and the helpers of credentials run on a transfer, which a partial clone starts by itself to fetch a missing object. The variables of the environment, `GIT_DIR`, `GIT_WORK_TREE`, `GIT_CONFIG_*` and the rest, change which repository and which configuration `git` reads. The six a reading reaches, the `clean` and `process` filters, `core.fsmonitor`, `textconv`, `diff.<driver>.command` and `diff.external`, were tried with the `git` of the Command Line Tools, 2.50.1, and of Homebrew, 2.56.1, on a repository made by a test: without the rules below each ran its program.

## Common rules

Every command Blossom runs with `git`, whatever it does, follows these. The data lives in one file, `sdks/adapter/source/git/rules.json`, which the TypeScript of the SDK imports and which any other implementation checks itself against.

- **Which `git`.** The first of these that is a regular file, executable, owned by the user or by root and writable by nobody else, after its links are resolved: `/opt/homebrew/bin/git`, `/usr/local/bin/git`, `/Library/Developer/CommandLineTools/usr/bin/git`, `/Applications/Xcode.app/Contents/Developer/usr/bin/git`. Never the `PATH` of an agent or of a hook, and never `/usr/bin/git`, which is not `git` but a launcher of the developer tools: without them installed it opens the dialog of the system that offers to install them, and it reads `DEVELOPER_DIR` to choose which tools it runs. Without any of the four, nothing runs and the reading says nothing.
- **How.** By an array of arguments, never a shell, in the folder it is about, with its standard input closed, its standard error dropped and its standard output read up to a limit. A program that passes its time is ended with its group of processes, `SIGKILL`, so a child it started ends with it.
- **The environment** is built from nothing, never inherited: `HOME` and `GIT_CEILING_DIRECTORIES`, both the home folder of the user, and from the file `PATH=/usr/bin:/bin`, `LANG=C`, `GIT_OPTIONAL_LOCKS=0`, `GIT_TERMINAL_PROMPT=0`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_PAGER=cat` and `GIT_ATTR_NOSYSTEM=1`.

| Variable | Why |
|---|---|
| Nothing inherited | `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT` and the rest would choose another repository or add configuration; a variable of the agent, such as `GIT_EXTERNAL_DIFF`, would run a program |
| `HOME` | Where `git` finds `~/.config/git/ignore`, so a file the user ignores everywhere is not listed |
| `GIT_CEILING_DIRECTORIES` | `git` does not look for a repository in the home folder or above it, as [names.md](names.md) reads none there: a session in `~/projects/notes` is not taken for a repository of the dotfiles in `~` |
| `PATH=/usr/bin:/bin` | What `git` finds by name is a program of the system |
| `LANG=C` | Output in one language and one encoding |
| `GIT_OPTIONAL_LOCKS=0` | A reading takes no optional lock and writes no index, so it never races the agent or the user and `post-index-change` has nothing to run for |
| `GIT_TERMINAL_PROMPT=0` | `git` never waits for a password |
| `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null` | Only the configuration of the repository is read, which the options below neutralize; the user's own configuration of Git, aliases, filters or a pager included, plays no part |
| `GIT_PAGER=cat` | No pager, even if one were asked |
| `GIT_ATTR_NOSYSTEM=1` | The attributes of the system are not read |

- **Options before every command**, from the file: `--no-pager`; `--no-optional-locks`, the same as the variable, said again on the command line; `--literal-pathspecs`, so no path is read as a pattern; and `-c core.fsmonitor=false`, `-c core.untrackedCache=false`, so no monitor runs and no cache of untracked files is written; `-c core.hooksPath=/dev/null`, so no hook can be found; `-c core.quotePath=false`, so a name is never escaped; `-c diff.external=`, so no external diff is named; `-c protocol.allow=never`, so no transfer starts, not even the one a partial clone starts by itself, and with it no `core.sshCommand` and no helper of credentials.
- **Filters.** No option of `git` turns every filter off, and their names come from the configuration of the repository. So before a command that could hash a file of the worktree, Blossom reads their names, `git config --null --name-only --get-regexp '^filter\.'`, which runs nothing, and passes `-c filter.<name>.clean=`, `-c filter.<name>.smudge=`, `-c filter.<name>.process=` and `-c filter.<name>.required=false` for each; an empty command is no filter. A name with `=`, which `-c` cannot carry, stops the reading. Git LFS is such a filter: a file it tracks is read as the pointer stored in the repository, never through `git-lfs`.
- **Failure is silence.** A `git` that is missing, ends with an error, passes its time or its output, or refuses the repository, as it refuses one owned by another user under `safe.directory`, gives nothing; nothing is logged, retried or shown.

## Commands that read

Each runs only after the common rules, and only from the SDK of the adapters, `readChanges` in `sdks/adapter/source/git/changes.ts`, when the host asks for what a session changed, see [changes.md](changes.md). Three seconds for all of them together and 1 MiB of output for each.

| Command | Options of its own, and why |
|---|---|
| `git config --null --name-only --get-regexp '^filter\.'` | The names of the filters, above. It exits 1 when there is none, which is not a failure |
| `git status --porcelain=v2 -z --untracked-files=all --no-renames --ignore-submodules=all` | The files that differ from the last commit, new ones not ignored included, each by its path from the root of the repository, whatever folder the session is in. `-z` so a name with a line break or a quote is read whole; `--no-renames` so a file is one entry and the answer does not depend on `diff.renames`; `--ignore-submodules=all` so no `git` runs inside a submodule, whose configuration was never neutralized |
| `git diff-index --numstat -z --no-renames --no-ext-diff --no-textconv --no-relative --ignore-submodules=all HEAD --` | The lines added and removed of each file the last commit knows, a binary as `-`. The plumbing `diff-index` and not `diff`, because `git diff HEAD` writes the index after refreshing it even with `GIT_OPTIONAL_LOCKS=0`, in 2.50.1 and in 2.56.1; `--no-ext-diff` and `--no-textconv` for the drivers of `.gitattributes`; `--no-relative` against `diff.relative`; `--` so `HEAD` is never a path |
| `git rev-list --count --since=<seconds> HEAD --` | How many commits reachable from `HEAD` have a date of commit at or after the moment the turn began. Reads no file of the worktree |

## Threats and the test of each

The tests run a real `git` on repositories each test creates in a temporary folder, with a temporary home; none touches a repository of the user.

| Threat | What holds it | Test in `sdks/adapter/tests/changes.ts` |
|---|---|---|
| `filter.<driver>.clean` or `process`, `core.fsmonitor`, `diff.<driver>.textconv` or `command`, `diff.external` of a repository run a program | The options and the neutralized filters | "%s, which git itself runs, is not run", one case for each, and the same repository runs the program under a plain `git` to prove it was armed |
| All of them at once, with a pager, a hook folder of the repository, `core.sshCommand`, `status.showUntrackedFiles=no`, `diff.relative` and colors | The same, and the options of each command | "no program the configuration of a repository names is run" |
| A reading writes the index, racing the agent, or runs `post-index-change` | `GIT_OPTIONAL_LOCKS=0`, `diff-index` | "the index is left as it was when a file was only touched" |
| A name with a line break, a quote, a reordering character, a leading `-` or 255 characters is misread or read as an option | `-z`, arguments without a path from the repository | "hostile names are named whole, without their folder" |
| A `git` that never ends or prints without end | Three seconds, then `SIGKILL` to its group; 1 MiB | "a git that takes too long is stopped at the limit", "a git that prints past the limit is stopped" |
| A `git` found through a `PATH` the agent chose, or one another user can rewrite | The fixed list, a trusted file | "without git in a trusted folder nothing is run" |
| A repository `git` refuses, such as one owned by another user | Failure is silence | "a repository git does not trust is a silent failure" |
| A folder that is not a repository, or a relative one | Nothing is read | "a folder that is not a repository, or a relative one, reads nothing" |
| A linked worktree or a merge in the middle are misread | `git` reads them as it reads any | "a linked worktree lists its own changes", "a merge in the middle lists its conflicts as modified" |

What no test holds: `git` itself is trusted, as the user's own program; a flaw of `git` in reading a hostile repository is a flaw of `git`. The configuration of the repository is still read: what it sets that runs no program, such as `core.excludesFile`, `core.attributesFile` or `core.worktree`, still shapes the answer, and a `core.worktree` that points far makes the reading pass its time and say nothing.

## Commands that write

Only for a new worktree of the new session panel, from the core, `crates/infrastructure/src/worktree`, when the user chooses a folder, starts a session in a new worktree, opens the panel or presses Remove twice; the rules of the worktree are [worktree.md](worktree.md). Ten seconds for a command that reads and two minutes for `worktree add` and `worktree remove`; 64 KiB of output; what `git` said, 4 KiB at most, cleaned to one line of 300 characters, reaches the panel and is never parsed.

What changes from the common rules, and nothing else:

- **The configuration of the user and of the machine is read.** `GIT_CONFIG_NOSYSTEM`, `GIT_CONFIG_GLOBAL` and `GIT_ATTR_NOSYSTEM` are left out, for every command of a worktree, the checks included, so the checkout and the check see the repository as the user's own `git` does: the filters of Git LFS, `core.autocrlf` and `core.excludesFile` live there. Without them a checkout leaves pointers of LFS instead of files, and a check counts as new what the user ignores everywhere. They are the user's and the machine's, not the repository's.
- **Filters: the user's run, the repository's do not.** In place of blanking every filter, Blossom reads, without running anything, `git config --local --includes --null --get-regexp '^filter\.'`, and the same with `--worktree`, `--global` and `--system`; for each `clean`, `smudge`, `process` or `required` the local configuration sets, it passes `-c` with the value of the global or system configuration, or with nothing, and `required=false` where it blanks a `process`, since an empty `process` is still a process to `git`. A filter the repository defines, or one it defines again under the name of the user's, never runs. A name with `=` stops the command. `.gitattributes` still chooses which of the user's filters a file goes through, as for the user's own checkout.
- **Hooks stay off when writing.** `core.hooksPath=/dev/null` holds for `worktree add`, so no `post-checkout` runs, of the repository or of the user; a user who prepares a checkout with one gets the files and not the preparation.
- **`--no-optional-locks` and `GIT_OPTIONAL_LOCKS=0` stay**: they skip only the optional refresh of the index; `worktree add` and `worktree remove` take the locks they need all the same. The check reads with `status --porcelain -z`, `stash list`, `worktree list --porcelain -z`, `show-ref` and `rev-list`, never `diff`, and a test shows the index is left as it was.
- **Submodules are never read**, `--ignore-submodules=all`, and a worktree with a `.gitmodules` is kept rather than read inside.

| Command | Why |
|---|---|
| `git rev-parse --is-bare-repository --is-inside-work-tree`, then `--path-format=absolute --git-dir --git-common-dir --show-toplevel --show-prefix` | Whether the folder can take a worktree, where the main checkout is, and the folder below its top |
| `git rev-parse --verify --quiet HEAD^{commit}`, `git symbolic-ref --quiet --short HEAD` | The commit shown and its branch; none means a repository without a commit |
| `git status --porcelain -z --untracked-files=… --ignore-submodules=all` | Whether the folder has changes that stay behind, and whether a worktree is clean |
| `git show-ref --verify --quiet refs/heads/blossom/<name>` | Whether a branch is taken |
| `git worktree add -b blossom/<name> -- <folder> <commit>` | Making it; `-b` refuses a branch that exists |
| `git worktree list --porcelain -z`, `git stash list --format=%gs`, `git rev-list --count HEAD … --not --exclude=blossom/<name> --branches --tags --remotes` | Nothing to lose |
| `git worktree remove -- <folder>`, `git branch -d -- blossom/<name>` | Removing it, never with `--force`; the branch only when merged |

The tests run a real `git` in repositories each test makes in a temporary folder; they are listed with their threats in [worktree.md](worktree.md#threats-and-the-test-of-each).

## Two implementations

The rules live in two places, which must not drift: the SDK of the adapters, `sdks/adapter/source/git/command.ts`, which imports `rules.json`, and the core, `crates/infrastructure/src/git/mod.rs`, which keeps them as constants. `the_rules_are_those_of_the_sdk_but_for_the_configuration_writing_reads` in `crates/infrastructure/src/git/tests.rs` reads `rules.json` when it is compiled and fails unless the programs and the options are equal and the environment is the file's without exactly the three variables above. Both add `HOME` and `GIT_CEILING_DIRECTORIES`, the home folder, and both take a program only when it is a regular, executable file of root or of the user that nobody else may write. Rejected: making worktrees in an adapter with the SDK's runner, which would need requests from the host to inspect a folder and remove a worktree, and would leave a worktree impossible to remove while the adapter that made it does not run.

## Consequences

- Blossom runs a program it did not ship and the user did not name for this, in the folder of a session, when a turn ends. [../permissions.md](../permissions.md) and [../privacy.md](../privacy.md) say when and for what.
- A user whose `git` lives elsewhere, such as in a folder of Nix or MacPorts, gets no reading. Rejected: the `PATH` of the login shell, which [commands.md](commands.md) uses to find agents, because a reading runs on content Blossom does not trust and the shell's `PATH` can be anything; `/usr/bin/git`, above.
- Rejected: reading `.git` by hand, which cannot count lines without reimplementing the index, the packs and the conversions; a library of Git, a dependency that would read the same hostile configuration with rules of its own; reading with the global configuration of the user, which brings the user's filters and pager back. Writing a worktree reads it, for the reason in "Commands that write".
