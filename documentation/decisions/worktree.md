# Blossom makes a new worktree itself, next to the repository, and removes only one with nothing to lose

**Status:** accepted. It closes decision 7 of [../roadmap/acting.md](../roadmap/acting.md), "Worktrees", for the screen "A new session from the notch". The place, the prefix of the branch, the limit of sixteen and the rule that opens on a new worktree are provisional: see "Acting on sessions" in [Provisional decisions](../roadmap/README.md#provisional-decisions). How Blossom runs `git` at all is [git.md](git.md); this decision adds what writing needs.

## Context

The approved design of the new session has "Works in: The folder / A new worktree". A worktree gives a session a checkout of its own, so two sessions of one repository do not mix their changes, and the user's folder stays as it was. But a worktree is a folder and a branch on the user's disk: it can hold work, and removing it the wrong way loses that work. The study left open where Blossom makes it, which branch it takes and who removes it.

### How it is done elsewhere

Read on 3 December 2026, from the documentation of each product; nothing was run.

- **Claude Code** has `--worktree [name]`, which makes `<repository>/.claude/worktrees/<name>` on a branch `worktree-<name>` ([worktrees](https://code.claude.com/docs/en/worktrees), [CLI reference](https://code.claude.com/docs/en/cli-reference)). By default it starts from the default branch of `origin`, which it fetches when it has not for a day; a setting starts from `HEAD` instead. A file `.worktreeinclude` of the project lists ignored files to copy, such as `.env`. An interactive session that ends in a clean worktree removes it, and asks when there is work. A run with `-p` takes a `git worktree lock` and cleans nothing: the documentation says headless runs leave their worktrees. A name already used opens that worktree again and may reset it. Hooks `WorktreeCreate` and `WorktreeRemove` replace the git part. *Documented.*
- **OpenCode** makes worktrees through its service, `POST /api/worktree`, in a folder of its data by default, on a detached `HEAD`, and runs the start command of the project in a shell when it makes one; `DELETE /api/worktree` takes `force` and checks no changes ([server](https://opencode.ai/docs/server/), [config](https://opencode.ai/docs/config/); the rest from its source). *Documented* for the routes, *source* for the rest.
- **Codex** has `--worktree` on the command line and a choice under the composer of its app; worktrees live in `$CODEX_HOME/worktrees`, start detached at the chosen branch with the uncommitted changes applied, copy what `.worktreeinclude` lists, run setup scripts of `.codex/`, keep the fifteen latest and snapshot one before deleting it ([git worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees.md)). *Documented.*
- **Apps that run several agents in parallel** document a worktree and a branch per task, a recognisable prefix for the branch, numbered names on a collision, setup scripts or a list of files to copy, and an archive that can be undone; at least one deletes worktrees past a limit without reading their state.

What the good ones share: the base is chosen on purpose and shown; the name is readable and never reused; a worktree with work is never deleted without asking; the app that starts a headless run owns its cleanup; and keeping the branch is the safe default.

## Decision

### Who makes it

**Blossom makes every worktree, the same way for every agent**, and then starts the session in it with `session/new` and that folder. The rule the user sees is one: a new worktree is a folder next to the repository on a branch `blossom/<name>`, whatever the agent.

- Claude Code's own `--worktree` was set aside: with `-p` it fetches `origin` by default, reuses and may reset a worktree of the same name, locks it and never cleans it; none of it was tried against the real program, and its cleanup lives in an interactive prompt the notch does not have. OpenCode's own route runs the start command of the project in a shell, makes no branch, and removes without a check of the changes. Both stay a proposal: an agent whose own worktrees keep Blossom's rules, tried by hand, could declare a capability `startInWorktree` in the manifest, and only then would the core send an optional `worktree` of `session/new`; an adapter that does not declare it never receives the field, as with every capability, so an older adapter cannot ignore it and start in the folder by mistake.
- **The protocol does not change.** The adapter receives a folder, as before; it does not know the folder is a worktree.

### Where it lives

`<parent>/<repository>.worktrees/<name>`, next to the main checkout of the repository: `~/code/blossom` makes `~/code/blossom.worktrees/fix-the-flaky-notch-tests`. For a folder below the top of the repository, the session starts in the same folder below the top of the worktree, so a session of `apps/web` of a monorepo works in `apps/web` of its worktree. A folder that is itself a linked worktree makes the new one next to the main checkout too, from its own commit.

- Rejected: inside the repository, `.blossom/worktrees/` or `.claude/worktrees/`, which nests a second copy of the project in the first: editors index it, watchers follow it, test runners and globs find every file twice, and keeping it out of `git status` means writing to `.git/info/exclude` or asking the user to change `.gitignore`. Blossom's folder in `~/Library/Application Support`, which macOS hides, so the user would not find their own work. A folder per agent, which is six places for one idea.
- Sibling folders cost what any checkout costs: dependencies installed again, and the space of the files.

### The name and the branch

- **From what the user wrote.** The first line with a letter of the prompt, its first five words in lowercase, accents taken off, anything else a hyphen, forty characters at most: "Fix the flaky notch tests and open a pull request" is `fix-the-flaky-notch-tests`. Without a letter or a digit, `session`. The panel shows it while the user types, with the branch and the folder it makes, and a field takes another name, which goes through the same rule, so `--force` becomes `force` and `../../etc` becomes `etc`. The rule leaves only `a`–`z`, `0`–`9` and single hyphens inside, so no name starts with `-`, holds `..`, `~`, `:`, `@{`, a space or `.lock`, and every one is a name `git check-ref-format` accepts and a folder name of one component. The branch is the name after `blossom/`, so the branches Blossom made are grouped and recognisable.
- **Never reused, never overwritten.** A folder that exists, or a branch that exists, is never taken. A name Blossom proposed and that is taken becomes `<name>-2`, up to `-9`; a name the user typed that is taken stops the start and says which branch or folder exists, keeping everything typed. `git worktree add -b` refuses an existing branch as well.
- **From the commit the folder is on**, the full hash read when the folder was chosen and shown, `From main at 1a2b3c4, in ~/code/blossom.worktrees/fix-the-flaky-notch-tests`, where the name typed shows made plain. Blossom never fetches and never touches a remote. Rejected: the default branch of the remote, which needs a fetch and starts the agent from code the user has not seen.

### What does not travel

A worktree holds what was committed. Before the start the panel says it in one line: "Uncommitted changes and ignored files such as .env stay behind." when the folder has changes, "Ignored files such as .env stay behind." when it has none, with "and submodules" when the repository has them, since `worktree add` does not check them out. Blossom copies no file, not even one a `.worktreeinclude` lists, and runs no install or setup script. Rejected: copying `.env`, which moves secrets on Blossom's own initiative; following `.worktreeinclude`, a convention of other tools that Blossom would be applying for an agent that never asked; carrying the uncommitted changes, which writes into the user's index or makes a stash the user did not ask for.

### When it is offered

"Works in" is drawn only when the core read the chosen folder and found a repository that can take a worktree: inside a working tree, not bare and not a worktree of a bare repository, not in the middle of a merge, a cherry-pick, a revert, a rebase or a bisect, with a first commit, and whose top is not the home folder. A folder outside any repository draws nothing, as before; the other cases say why in one line, "A new worktree is not offered: …". Every agent the panel offers can start in a worktree, since the agent only receives a folder. The choice goes back to The folder whenever another folder is chosen. It opens on A new worktree only when a session Blossom started is still working in that very folder, the case the study names: a second session would mix its changes with the first.

### Showing it

- A session in a worktree stacks in the project of its repository, since the adapters name the project after the main checkout, and shows its branch `blossom/<name>`.
- Detail of a session Blossom started in a worktree says "In the worktree ~/code/blossom.worktrees/fix-tests".
- **Worktrees Blossom made** are listed in the new session panel, below the folders, each with its name, repository and folder. They are not remembered folders: a click on one chooses it as the folder of the next session, which is how a worktree is returned to; the folder of a session in a worktree is not added to the remembered folders.
- The jump of a session Blossom started goes nowhere yet, as for any such session: it runs in no terminal.

### Removing it

**Nothing to lose** is exact, and checked by the core again just before removing, with `git` in the worktree and in its repository:

1. The folder exists and `git worktree list --porcelain -z` of the repository lists it. Otherwise the user removed it by hand or it is no longer a worktree of that repository: Blossom forgets it and runs neither `prune` nor anything else.
2. It is not locked.
3. It has no `.gitmodules`. A submodule can hold work of its own, and reading it would run git inside it with a configuration Blossom does not neutralise, so a worktree with submodules is never offered for removal; the user removes it with git.
4. `git status --porcelain -z --untracked-files=all --ignore-submodules=all` prints nothing: no change to a tracked file, staged or not, no file that is not tracked and not ignored, no conflict. It runs with `--no-optional-locks`, so reading never writes the index.
5. No entry of `git stash list` was made on its branch (`WIP on blossom/<name>:` or `On blossom/<name>:`). A stash lives in the repository and survives the removal, but it is work the user left for that worktree.
6. `git rev-list --count HEAD refs/heads/blossom/<name> --not --exclude=blossom/<name> --branches --tags --remotes` is zero: every commit of the worktree's `HEAD` and of its branch is also on another branch, a tag or a remote-tracking branch. A commit not pushed and not merged keeps it; a branch merged, or pushed as git last saw the remote, does not; a branch deleted while the worktree's `HEAD` still has commits of its own keeps it.

Ignored files, such as installed dependencies or a `.env` the user made in the worktree, do not count, as `git worktree remove` does not count them; the decision says it, and the panel says what each kept worktree has.

- **Only on a second press, never alone.** A row whose check found nothing to lose shows Remove; the first press turns it into "Press again to remove" for three seconds, as Stop does. A worktree where a session Blossom started still works shows "A session works in it" and no Remove. Nothing is removed when a session closes, when Blossom quits, past a limit, or after a time. Rejected: offering it when the session closes, which puts a destructive button next to a session the user is still reading; removing clean worktrees by themselves, which deletes a folder the user may have opened in an editor.
- **Then `git worktree remove -- <folder>`, without `--force`**, which refuses by itself if something changed since the check, and **`git branch -d -- blossom/<name>`**, which deletes the branch only when git finds it merged into the checkout of the repository or into its upstream. Otherwise the branch stays and the panel says so: "Removed fix-tests. Its branch blossom/fix-tests stays."
- **What it keeps.** A kept worktree says why in its row: uncommitted changes, a stash, the number of commits on no other branch, locked, submodules, or what git said. It stays listed, with its folder, so the user can open it or start a session in it.

### What Blossom keeps

The worktrees it made, sixteen at most, latest first, in `state.json` next to the configuration under `worktrees`: the folder, the branch, the repository and when. A worktree past the sixteenth, or one found missing, is forgotten from the list, never removed from the disk. When the file is read, an entry whose folder is not `<repository>.worktrees/<name>` of its own branch is dropped, so an edited file cannot point the removal at another folder. See [../privacy.md](../privacy.md#what-it-keeps).

### Running git to write

The core runs `git` in `crates/infrastructure/src/git/`, behind the port `Worktrees`, with the rules of [git.md](git.md): the first of four fixed programs that is a regular, executable file of root or of the user that nobody else may write, never the `PATH` nor `/usr/bin/git`; `HOME` and `GIT_CEILING_DIRECTORIES` set to the home folder, so a repository of dotfiles in the home folder is never taken for the folder's; an argument list and no shell; an environment built from nothing; the global options that neutralise what a repository may configure; ten seconds for a read, two minutes for `worktree add` and `worktree remove`, after which the process group is killed; 64 KiB of output and 4 KiB of what git said, which reaches the panel cleaned of control characters, one line, 300 characters at most, and is never parsed. Every value of the user reaches git after `--`, where git takes it, and is already a plain name.

What writing changes from those rules, and nothing else:

- **The configuration of the user and of the machine is read.** `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1` and `GIT_ATTR_NOSYSTEM=1` are left out for every command of a worktree, the checks included, so that the checkout and the check see the repository as the user's own git does. Those files are the user's and the machine's, not the repository's: they hold the filters of Git LFS, `core.autocrlf` and `core.excludesFile`. Without them a checkout leaves pointers of LFS instead of files and other line endings, and the check counts as new the files the user ignores everywhere.
- **What the repository configures is not trusted**, and what can be turned off is turned off on the command line, which wins over every file: `core.fsmonitor=false`, `core.hooksPath=/dev/null`, `diff.external=`, `protocol.allow=never`. So `worktree add` runs no `post-checkout` hook, of the repository or of the user. Gained: a click in the notch never runs a program the repository names. Lost: a user who prepares a checkout with a `post-checkout` hook gets the files and not the preparation, and the agent or the user runs it.
- **Filters: the user's run, the repository's do not.** No option of git turns every filter off, and a checkout of Git LFS needs its own. Before any command of a worktree, Blossom reads, without running anything, the variables `filter.<driver>.*` the local configuration of the repository defines, with its includes, and those of the global and system configuration; for each `clean`, `smudge`, `process` or `required` the repository sets, it passes `-c` with the value the user's own configuration gives, or with nothing, and `required=false` where it blanks a `process`. So a filter the repository defines, or one it redefines under the name of the user's, such as `lfs`, never runs, and the user's runs as the user configured it. A driver whose name holds `=`, which `-c` cannot carry, stops the command. What remains: `.gitattributes`, which the repository writes, chooses which of the user's filters a file goes through, as it does for the user's own `git checkout`.
- `--no-optional-locks` and `GIT_OPTIONAL_LOCKS=0` stay: they skip only the optional refresh of the index, and the locks `worktree add` and `worktree remove` need are taken all the same.

## Threats and the test of each

The tests of git run the real `git` in repositories each test makes in a temporary folder; none runs in a repository of the user or in this one.

| Threat | What holds it | Test |
|---|---|---|
| A name starting with `-` is read as an option, or a name walks out of the folder | The name keeps only `a`–`z`, `0`–`9` and hyphens; every value after `--` | `a_hostile_name_becomes_a_plain_one_that_git_takes_for_a_branch_and_a_folder` in `crates/application/src/worktree/name.rs`; `a_hostile_name_reaches_git_as_a_plain_branch_and_folder` in `crates/infrastructure/src/worktree/tests.rs` |
| An existing branch or folder is reused or overwritten | Both checked before, `-b` refuses, a typed name stops | `a_proposed_name_that_is_taken_is_numbered_and_a_typed_one_is_refused` |
| The worktree starts from another commit than the one shown, or carries secrets | The hash read with the folder; nothing copied | `a_worktree_is_made_next_to_the_repository_on_a_new_branch_at_the_commit_shown` |
| A worktree with work is removed | The six conditions, checked again before `worktree remove`, which runs without `--force` | `every_kind_of_work_keeps_a_worktree`, `commits_found_on_another_branch_or_remote_leave_nothing_to_lose`, `removing_takes_the_folder_and_the_branch_only_when_it_is_merged` |
| A worktree the user removed by hand makes Blossom prune or fail | Forgotten, nothing run | `a_worktree_removed_by_hand_is_only_forgotten` |
| The repository runs a program through `core.fsmonitor`, a hook, `diff.external` or a filter of its own | Turned off on the command line; its filters given the user's values or none | `nothing_the_repository_configures_runs_but_the_filters_a_checkout_needs`: the witnesses of the monitor, of the hooks of `.git/hooks` and of `core.hooksPath`, of the external diff, of a `smudge` and a `process` of the local configuration and of a local filter that takes the name of the user's are never written; the one of the user's global filter is |
| Checking writes the index under the user, or a submodule hides work | `--no-optional-locks`; a worktree with submodules is kept | `reading_a_folder_and_checking_a_worktree_leave_the_index_as_it_was`; `every_kind_of_work_keeps_a_worktree` |
| A bare repository, a merge under way, a repository without a commit, the home folder | Not offered, and said | `a_folder_that_cannot_take_a_worktree_says_why` |
| `git` missing, replaceable by another user, slow, loud or saying something hostile | Four fixed programs, of root or the user and written by nobody else; killed at its time; bounded and cleaned | `git_is_taken_only_from_the_fixed_folders_as_a_regular_program`, `a_git_that_runs_too_long_is_stopped_and_its_output_is_bounded`, `what_git_says_when_it_fails_is_kept_short_and_without_control_characters` in `crates/infrastructure/src/git/tests.rs` |
| An environment or an argument reaches a shell | `Process` with arguments, an environment from nothing | `git_runs_with_an_environment_built_from_nothing_and_the_options_before_the_order` |
| An edited `state.json` points the removal at another folder | Read back only as `<repository>.worktrees/<name>` of its branch | `made_worktrees_live_in_the_state_and_only_a_folder_next_to_its_repository_is_read_back` in `crates/infrastructure/src/storage/file.rs` |
| An adapter makes or removes a worktree | Only intents of the panel; an adapter cannot report one | `no_adapter_can_report_a_worktree` in `crates/application/src/fresh/tests.rs` |
| A worktree is removed under a session that works in it, or without a second press | In use shows no Remove; two presses within three seconds | `a_worktree_a_working_session_blossom_started_runs_in_is_not_removed`; `aWorktreeIsRemovedOnlyWhenTheCoreFindsNothingToLoseAndOnASecondPress` in `apps/macos/tests/worktrees.swift` |

What no test holds: a session of the user's terminal working in a worktree Blossom made is invisible to the core, since the protocol does not carry the folder of a session, so Remove may show for it when its folder is clean; git's own refusal and the second press are what stand there. The remote-tracking branches are as the last fetch of the user left them.

## Consequences

- A new session can run in a worktree with every agent that can start one, with no change to the protocol or to the adapters.
- Blossom writes in the user's disk: a folder next to the repository, a branch, and the administrative files of git in `.git/worktrees`. [../privacy.md](../privacy.md) and [../permissions.md](../permissions.md) say when.
- Rejected, as a whole: leaving worktrees to each agent, which makes six places and six rules of cleanup, some with none; removing nothing ever, which leaves the user to find and clean every folder by hand.
