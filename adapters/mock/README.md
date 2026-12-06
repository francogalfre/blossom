# Mock adapter

The adapter `bun run dev` runs. It plays a scripted set of sessions so every surface of the notch can be seen without a real agent; what it plays, second by second, is in [the contributing guide](../../documentation/contributing.md). `source/pipeline.ts` is the mock CI/CD service, GitHub Actions.

## Which request opens first

An argument `--first=<request>` in the configuration asks that request three seconds after the mock starts, once both sessions run, instead of at its time, so its panel opens first without answering the ones before it: `question`, `command` for the test suite with its command, `plan` for the plan with Keep planning taking a note, `edit` for the diff of two files, or `questions` for the two questions, the second typed. The others keep their time and wait behind it. A number among the arguments is still how many agents it announces:

```json
{ "adapters": [{ "command": "bun", "arguments": ["run", "source/main.ts", "--first=edit"] }] }
```

## Several things waiting at once

With `--waiting` the mock plays nothing of the above. It also announces GitHub Actions, starts Claude Code's `Add the usage endpoint` of `api`, `Refactor the reducer` and `Write the changelog`, Codex' `Fix the flaky notch tests` and `Review the settings pane`, all of `blossom`, and the run `Deploy` of `website` on `main`, and three seconds later, at once, Claude Code finishes `Refactor the reducer`, `Deploy` fails at `Package`, 3 of 4, Claude Code asks which database to use and Codex asks to run the test suite with its command. Four things wait together and two sessions keep working, so the inbox opens by itself:

```json
{ "adapters": [{ "command": "bun", "arguments": ["run", "source/main.ts", "--waiting"] }] }
```

`bun test ./tests/opening.ts` checks the arguments.

## Plan limits

Claude Code offers the limits of its plan as `files`, and Codex as `command`, so both kinds can be seen; see [the study](../../documentation/roadmap/limits.md).

| Agent | 5 h window | Weekly window |
|---|---|---|
| Claude Code | 74 % at the start, one point more every 90 seconds: 75 % after a minute and a half, 76 % after three | 31 %, one point more every ten minutes |
| Codex | 38 %, the same pace | 12 %, the same pace |

The 5 h window resets 2 h 10 min after the mock starts, the weekly one 3 days and 12 hours after. Any other agent answers that its plan has no limits.

- Claude Code is read whenever the core asks: open peek and its line shows `5 h 74% · week 31%`, and changes as the minutes pass.
- Codex is read only while "Start command lines to read limits" is on in Settings > General, as an agent whose limits need its command line. With the switch off its group shows no line.
- With "Warn when a plan limit passes" at 75 %, the first read after a minute and a half, while peek shows Claude Code or after a turn of Claude Code ends, raises one toast for its 5 h window. It shows once no panel is open, and that window raises no second one.

`bun test ./tests/limits.ts` checks the numbers.

## What a session changed

Claude Code declares `changes`. When a turn of one of its sessions ends, the core asks the mock what changed, and the mock answers, without running `git`, three files: `reducer.rs` with +48 −12, `peek.rs` with +31 −19 and `projects.rs`, new, with +17; 96 lines added and 31 removed, not committed. The reply panel of a finished session of Claude Code lists them, its detail says `3 files · +96 −31 · not committed`, and its row in the inbox, with `--waiting`, says "Claude Code finished, 3 files not committed". Any other session answers nothing. With "Show what a session changed" off in Settings > General, the core does not ask. `bun test ./tests/changes.ts` checks the answer.

## Acting

Claude Code declares `start`, `prompt` and `cancel`, and Codex only `prompt`; see [the study](../../documentation/roadmap/acting.md). Acting is off for both until it is turned on, in Settings > Agents or in the configuration, under `acting` of the mock's entry:

```json
{ "adapters": [{ "command": "bun", "arguments": ["run", "source/main.ts"], "acting": ["claude", "codex"] }] }
```

- A reply to Claude Code's session, from the toast it raises when it completes after four seconds or from its detail with `R`, works three steps of 400 ms and completes, so the reply panel shows its steering form for a moment and comes back to done.
- A reply to Codex's session is refused as held by its terminal, so the panel says "Not sent: another process holds this session" and gives the text back to the field.
- A turn stops on a cancel, whether a reply started it or the mock plays it by itself: Stop on Claude Code's `Refactor the reducer` in its first four seconds ends its steps there and completes it, and Interrupt sends what was typed right after. A request or a question the script asks later still comes.
- With `--without-cancel` among the arguments, Claude Code declares `start` and `prompt` and not `cancel`, as an adapter that can stop the sessions it started and not a turn in a terminal: Stop and Interrupt show on a session Blossom started and stop its turn, and not on `Refactor the reducer`, which takes a reply and cannot be stopped from the notch.
- When Blossom quits or turns the mock off, the mock closes the sessions Blossom started before it exits.
- A session Blossom starts asks a permission on its first turn, the command or the edit of its approval preset.
- "New session" in the command bar, or `N` in peek, opens the new session for Claude Code once acting is on for it: Codex does not declare `start`, so it is not offered. Choose a folder, write what it should do and press `⌘↩`: the session the mock starts has the name of the folder as its project, is titled after the first line of what you wrote, and asks its permission in the notch. The folder is then listed first next time, in `state.json` next to the configuration.
- **A new worktree.** Choose a folder of a repository with a commit, such as a scratch one made with `git init /tmp/probe && git -C /tmp/probe commit --allow-empty -m start`: "Works in" appears, and A new worktree shows the name proposed from what you typed, the branch and the folder it makes. `⌘↩` makes `/tmp/probe.worktrees/<name>` on `blossom/<name>` with your `git`, and only then starts Claude Code's session there; the mock names it after the repository and the branch with the same code as the real adapters, so it stacks under `probe` in peek with `blossom/<name>`. Open the panel again: the worktree is listed under "Worktrees Blossom made", and Remove, pressed twice, removes it when nothing would be lost. Never pick a repository of yours for this. `bun test ./tests/steering.ts` checks the naming with a repository of files it writes in a temporary folder.
