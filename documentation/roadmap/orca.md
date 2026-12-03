# Orca

**Question.** Orca is a desktop app that runs coding agents for the user, each in a worktree: in terminals of its own, or in a chat it draws. It is not an agent, so it has no adapter of its own. Do its sessions show in Blossom today, can Blossom say that a session runs in Orca, and can a jump reach the terminal of the session inside Orca?

**Answer.** Its agents in terminals are the agents' own command lines in a pseudo terminal, so they report through Blossom's hooks like any terminal, and its chats of Claude Code are expected to report too, under an entry point of Orca's own that the guard of the hook lets through. Built in this change: the core recognizes Orca by its bundle identifier or by the terminal program it sets, detail says "In Orca" among the context, and the jump brings Orca forward. Orca has a documented command to show one of its terminals, `orca terminal switch --terminal <handle>`, but the handle reaches the hook only in a variable the shared capture of the SDK does not read; reading it changes the installed hooks of every adapter, so it is left as a proposal, measured below. Nothing was tried against a real Orca.

## Sources

Read on 3 December 2026. No Orca and no agent was installed or run; nothing on the Mac of the maintainer was read, and no command was sent to a running Orca.

| Source | What |
|---|---|
| [stablyai/orca](https://github.com/stablyai/orca), MIT | Commit `833d887e` of 3 December 2026, version 1.4.214. Read, not copied |
| [Agent hooks & memory](https://orca.dev/docs/agents/hooks-memory) | "Hooks you already have will run when Orca launches the agent in a worktree of that repo"; Orca's own status hooks |
| [Orca CLI reference](https://orca.dev/docs/cli/reference) | `orca terminal switch --terminal <handle> --json`; handles are scoped to a run of Orca; without `--terminal`, the active terminal of the current worktree |
| [Chat UI](https://orca.dev/docs/agents/native-chat) | A structured chat keeps its state in Orca and starts the agent with the command and arguments of its settings |
| `skill-guides/orca-cli.md` of the repository | "In a terminal, `ORCA_TERMINAL_HANDLE`, when set, is your own handle" |

## How Orca starts each agent

| Where | How | Evidence |
|---|---|---|
| A terminal of Orca | The agent's command line, typed into a shell in a pseudo terminal that Orca or its daemon of terminals owns. `TERM_PROGRAM=Orca`, and `ORCA_TERMINAL_HANDLE=term_<uuid>` for that terminal | `src/main/providers/local-pty/local-pty-spawn-environment.ts:66`, `src/main/daemon/pty-subprocess/spawn-environment.ts:184`; `src/main/runtime/terminal/identity/preallocated-terminal-handles.ts:45`; `src/main/ipc/pty/provider/local-configure.ts:136` |
| A chat of Claude Code | `claude` with JSON streams through the Agent SDK, no terminal, with `CLAUDE_CODE_ENTRYPOINT=orca` and the user, project and local settings | `src/shared/agent-launch/startup/claude-chat-entrypoint.ts:4`; `src/main/claude/structured/launch/claude-discovery-options.ts:6` |
| A chat of Codex | `codex app-server`, which turns off only Orca's own hooks for that run | `src/main/codex/structured/launch/codex-structured-launch-resolution.ts:228`; `codex-structured-orca-hooks-off.ts` |
| Background work | Runs of `claude` for text, with `{"disableAllHooks":true}` | `src/shared/text-generation/launch/claude-background-run-isolation.ts:44` |
| Another account | Orca can point an agent at a home of its own for another account, `CODEX_HOME` or `CLAUDE_CONFIG_DIR` | `src/main/ipc/pty/host-env/codex-home.ts`; `src/main/claude/claude-stream-json-connection.ts` |

The app is `com.stablyai.orca` (`config/electron-builder.config.cjs:158`), also for its hourly builds. Orca installs status hooks of its own into the agents' settings, next to the user's ([Agent hooks & memory](https://orca.dev/docs/agents/hooks-memory)); they live beside Blossom's and post elsewhere.

## Do its sessions show today

- **In a terminal of Orca: yes, expected.** It is the interactive command line, with the entry point of a terminal, the user's settings and a terminal device, so the hooks of Blossom post as in any terminal, for every agent Blossom connects. *Documented* for the repository's hooks, *supposed* from the source for the user's.
- **A chat of Claude Code: yes, expected.** `orca` is not `sdk-cli`, and the chat loads the user's settings. A chat of Codex too, once its hooks are trusted: Orca turns off only its own.
- **Counted twice: no.** A chat or a terminal is one session of the agent. The background runs turn hooks off.
- **Not shown:** an agent started under another account in Orca, whose home is not the one Blossom wrote; an agent on a remote host or in WSL, outside the Mac.
- **Permissions.** In a terminal, the same as any terminal. In a chat that asks, Orca's own approval and Blossom's hook meet as in T3 Code, see [t3.md](t3.md#do-its-sessions-show-today): not tried.

## Where it runs

In a terminal of Orca the hook finds a terminal device, `TERM_PROGRAM=Orca` and, *supposed* as everywhere, `__CFBundleIdentifier=com.stablyai.orca` inherited from the app through its daemon. In a chat, no device, and the same bundle. `AgentApplication::of` in `crates/application/src/jump/agent.rs` names Orca from either, and detail draws "In Orca" as the first chip of the context; see [t3.md](t3.md#where-it-runs) for why the rule is in the core. A tmux started in Orca and attached elsewhere keeps the bundle of Orca, as [../decisions/place.md](../decisions/place.md) says of any terminal.

## The jump

Built: the plan is the application, `com.stablyai.orca`, brought forward when it runs. Orca is no terminal the jump can script: it has no Apple Events of its own, and its tabs are not those of Terminal, iTerm2 or Ghostty.

### Proposal: `orca terminal switch`, not built

The command and its argument, from the CLI's own specification (`src/cli/specs/core.ts`, around line 203): `orca terminal switch --terminal <handle> [--json]`, "Ask Orca to show a terminal tab", whose note says agents "should run it only when the user asked to switch", which a jump keeps. Without `--terminal` it shows the active terminal of the worktree of the current folder, which is not the session's. The handle is `term_` and a UUID, the value of `ORCA_TERMINAL_HANDLE` in that terminal, valid while that run of Orca lasts. The CLI is installed at `/usr/local/bin/orca` when the user registers it in Settings > Experimental > CLI (`src/main/cli/installation/cli-install-constants.ts:1`), one of the fixed folders of `ProgramFinder`; it talks to the running Orca over its own connection.

What it would take:

| Piece | Change | Cost |
|---|---|---|
| Capture | `ORCA_TERMINAL_HANDLE` read by `terminalCapture` and sent as one more header, in `sdks/adapter/source/hook/terminal.ts` | The text of the hook of a prompt changes for every adapter that captures the terminal, the twenty with hooks, so every connected agent shows "not the ones this Blossom installs" in Settings > Agents until the user presses Repair, and Codex and CodeBuddy Code then ask for their hooks to be reviewed again. The modules of Pi, Oh My Pi, Gajae-Code, Amp and MiMoCode name the variables they send, so they change too and need Repair. The shell reads one more variable: no measurable time next to the walk of the processes |
| Protocol | A field of `terminal`, such as `orcaTerminal`, an addition within version 1 | `SessionTerminal` in `crates/protocol`, the schema, the SDK, `Terminal` in the domain with its check, `term_` and 36 of hexadecimal digits and `-` |
| Plan | A pane step `Orca { handle }`, before the application | `JumpPlan::of` and its tests |
| Platform | `orca terminal switch --terminal <handle> --json` through `ProgramLauncher`, by its arguments, from `/usr/local/bin`, three seconds at most, the handle checked again by `TerminalValues` | A test with a double of `orca` that writes down its arguments, as `apps/macos/tests/launching.swift` does for the others. *Supposed*: that the CLI, which runs as Node, answers within three seconds |

It brings the user to the tab of the session inside Orca, from a terminal of Orca only; chats have no such handle. The maintainer decides whether that is worth one Repair for every user; it can ride with the next change that alters the capture anyway.

## Not verified

- That a session in a terminal of Orca and a chat of Claude Code reach Blossom, and that a chat of Codex does once its hooks are trusted.
- That `__CFBundleIdentifier` is Orca's in its terminals and chats, also after Orca restarts and its daemon keeps the terminals.
- That a jump brings Orca forward.
- What a permission request does in a chat that asks.

The steps are in [checks.md](checks.md#59-t3-code-and-orca).

## Decisions for the maintainer

1. Whether to capture `ORCA_TERMINAL_HANDLE` and add the step of `orca terminal switch`, at the cost of a Repair of every connected agent; alone or with the next change of the capture. **Decided on 3 December 2026: with the next change that already asks every user to repair, not alone.** The guard of [fx.md](fx.md) goes in the same change.
2. Whether "In Orca" in detail is the right place and words.
3. The same question as for T3 Code about the permission requests of a chat: held by Blossom, as today, or left to Orca.
