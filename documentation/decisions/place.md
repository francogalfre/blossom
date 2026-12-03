# A session may say which terminal it runs in, and Blossom only brings that terminal forward

**Status:** accepted. Provisional, for the maintainer to confirm: see "Where a session runs" in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Context

The notch shows that a session needs you; the user then looks for its terminal among windows, tabs and panes. To go there in one step Blossom needs to know where the session runs, and only the process of the agent knows: its terminal device, the processes above it, and what each terminal program and multiplexer puts in its environment. The hooks run in that process tree, the adapter does not.

## Decision

- **A typed object, not a map.** `session_info_update` carries an optional `terminal`, an object of optional fields: `device`, `processes`, `program`, `bundleIdentifier`, `itermSession`, `tmuxSocket` and `tmuxPane`, `weztermSocket` and `weztermPane`, `kittySocket` and `kittyWindow`, `zellijSession` and `zellijPane`, `cmuxSurface` and `zed`. A later one replaces it. A terminal the host cannot read is dropped, and the rest of the update stays. Within version 1, as `project` was.
- **The hook of a prompt finds it.** A piece of shell in the SDK, `terminalCapture`, walks up from the parent of the hook with `/bin/ps -o ppid= -o tty=`, sixteen processes at most, and keeps the first terminal device that is not `??` and every process it passed; it reads `TERM_PROGRAM`, `__CFBundleIdentifier`, `ITERM_SESSION_ID`, `TMUX`, `TMUX_PANE`, `WEZTERM_PANE`, `WEZTERM_UNIX_SOCKET`, `KITTY_WINDOW_ID`, `KITTY_LISTEN_ON`, `ZELLIJ`, `ZELLIJ_SESSION_NAME`, `ZELLIJ_PANE_ID`, `CMUX_SURFACE_ID` and `ZED_TERM`. Only the hook of a prompt runs it, once a prompt, because walking the processes costs about 50 ms: `UserPromptSubmit` of Claude Code, and the hook of a prompt of each other agent with hooks. Antigravity CLI has no event of a prompt and calls a hook before every call to the model, so it runs in its `SessionStart`, once a conversation, and the adapter keeps what it found until the conversation starts working.
- **It travels in headers.** `terminalHeaders` adds one header per value, `Blossom-Terminal-Device`, `Blossom-Tmux-Pane` and the rest, next to `Blossom-Process`, so the payload of the agent reaches the adapter as it was. A header with an empty value is not sent.
- **Checked three times.** The shell keeps a value only when it is 256 characters at most of letters, digits and `. _ : / % @ , + = -`, so no value can end a header or start another. `terminalOf` in the SDK and `Terminal::kept` in the core check each field again: a device is `/dev/tty` and a name of lowercase letters and digits, a process a positive number, an identifier 128 characters at most of a fixed set, a socket an absolute path with no `..`. A field that fails is dropped alone.
- **Kept, never shown.** The core keeps it on the session, in memory, until the session leaves. Nothing of it is drawn, saved, logged or put in a diagnostic.
- **A jump only brings the application forward, for now.** The intent `JumpToTerminal` names a session. The core passes its terminal to the port `Terminals` only when the bundle identifier of its application is known, and `SessionDetail.canJumpToTerminal` says so. The app asks macOS to open that application, as Finder would, with `NSWorkspace.openApplication`: no Apple Events, no Accessibility, no Automation, no new permission or entitlement. Finding the window, the tab or the pane of each terminal is later work, behind the same port and with the fields above.
- Every adapter with hooks captures it: Claude Code, Kimi Code and Mistral Vibe first, then Codex, Gemini CLI, the Cursor CLI, Copilot CLI, Grok Build and Kiro CLI in the hook of a prompt, and Antigravity CLI at the start of a conversation. Those seven send a session's terminal through `SessionPlaces` of the SDK, which sends it again only when it changes. OpenCode does not: its sessions run behind a background service, which no hook of a terminal reaches.

## Threats and the test of each

| Threat | What holds it | Test |
|---|---|---|
| A variable of the environment that holds a line break forges another header, or a body | The shell drops any value with a character outside its set | "a hostile value travels as nothing and a missing one does not break it" in `sdks/adapter/tests/terminal.ts`; "the adapter reads the terminal the hook of a prompt found" in `adapters/claude/tests/hooks.ts` |
| A very long value leaves no room to start `curl`, and the event is lost | 256 characters at most in the shell | The same test of the SDK |
| An agent that checks the variables of a hook refuses it and notes a failed hook at every event | Every variable but `HOME` is named with a default | "names no variable without a default" in the SDK and "the only variable a hook names without a default is HOME" in the adapters of Claude Code, Codex, Copilot CLI, Antigravity CLI, Grok Build and Kiro CLI |
| A shell that refuses unset variables fails the hook | Every variable is named with a default | The test of the SDK runs with `nounset` in `sh`, `bash` and `zsh`; the hooks tests of each adapter run the hook of a prompt in the shells its agent may use, with `nounset` and hostile surroundings |
| A relative or climbing socket path leads later code to another socket | Only an absolute path without `..` | `a_terminal_keeps_what_passes_its_check_and_drops_the_rest` in `crates/domain/src/session/terminal.rs`; "keeps what passes its check" in the SDK |
| A device that is not a terminal | Only `/dev/tty` and a plain name | `a_device_is_a_terminal_device_and_nothing_else` |
| The terminal of a session shows somewhere or reaches a report | It is drawn nowhere | `the_terminal_of_a_session_is_shown_nowhere_and_never_reaches_a_diagnostic` in `crates/application/src/jump.rs` |
| A jump goes somewhere Blossom does not know | Only a session with a known bundle identifier, and only opening that application | `a_jump_goes_to_a_terminal_whose_application_is_known_and_nowhere_else` |

What no test holds: `__CFBundleIdentifier` is what started the shell. A tmux server started in one terminal and attached from another keeps the first, so the jump brings the first forward until the next prompt of a session started elsewhere. The value can name any application the user has; opening it is what the user could do from Finder, with no document and no argument.

## Consequences

- The notch can later take the user to the pane of a session, terminal by terminal, without asking the agents for anything new.
- A prompt waits for the walk of its processes, about 50 ms with seven of them, once per prompt.
- Rejected: a map of variables, which no one could check field by field; reading the terminal from the adapter, which does not run in it; capturing at every hook, which costs the walk at every tool call; wrapping the payload of Claude Code, which would change what the adapter reads; AppleScript now, which needs Automation for each terminal and is the work of each terminal.
