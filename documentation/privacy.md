# Privacy

What Blossom reads, what it keeps, where it keeps it, and every connection it can make. The permissions it asks for, of macOS and of plugins, are in [permissions.md](permissions.md).

In short: Blossom has no account, no server of its own that it reports to, no telemetry, no analytics and no crash reporting. What it shows stays on the Mac. It reaches the network only when you ask for the catalog, through a plugin you granted a host, or through an adapter you added; one included adapter, Claude Code's, reaches Anthropic through your own `claude` only to read the limits of your plan, and only after you turn that on.

This page describes `main`. When a change makes a sentence here untrue, that change updates it.

## What it reads

| What | From | When |
|---|---|---|
| Its configuration | `~/Library/Application Support/Blossom/configuration.json`, or the file `BLOSSOM_CONFIGURATION` names, and `state.json` next to it | At start |
| Its plugins | The folder `plugins` next to the configuration | At start, and when you add one |
| What the adapters report | The standard output of each adapter Blossom started | While the adapter runs |
| The pointer | Where it moves and where it is pressed, anywhere on the screen | While the ear is drawn, to know when the pointer reaches the notch |
| One shortcut | The global shortcut you chose, `⌥ Space` by default | Always; no other key is read outside Blossom's own panels |
| Full screen | Whether the app in front fills the screen | Always, to hide the ear |
| Windows of the app in front | The place and size of each window the app in front shows, from the window list of the system; not their names or what they show, and nothing is kept | Once a second, only while "Hide in full screen apps" and "Hide over apps that fill the screen" are both on and the notch can be seen |
| Tokens of plugins | The Keychain | When a plugin's request to that host needs it |
| Where your tools are | The `PATH` your login shell prints, `$SHELL -l -c`, run once per launch for 3 seconds at most, and a few usual folders | At start, to find Claude Code, Codex, Gemini CLI, the Cursor CLI, OpenCode, Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI and `gh`; nothing found is run by this |
| The hooks file of each tool | `~/.claude/settings.json`, `~/.codex/hooks.json`, `~/.gemini/settings.json`, `~/.cursor/hooks.json`, `~/.copilot/hooks/blossom.json`, `~/.gemini/config/hooks.json`, `~/.grok/hooks/blossom.json`, `~/.kiro/hooks/blossom.json` | At start and when the Agents pane opens, to say whether Blossom's hooks are there; only Blossom's entries are looked at, and nothing read is shown |
| Your repositories | `gh repo list`, as you | Only when you turn GitHub Actions on in the Agents pane |

**Adapters.** An adapter is a program Blossom starts, which tells it about sessions in JSON over its standard output. What it reads to learn that is its own, and its guide says it. The adapters of this repository:

| Adapter | Reads | Note |
|---|---|---|
| Claude Code, Codex, Gemini CLI, Cursor CLI, Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI | The payload of the tool's hooks, posted to a socket only your user can open, in `~/Library/Application Support/Blossom/<tool>/socket` | Wherever a session is listed, three things of it are shown, and only these: the first line of the first prompt of a session, as its title, cut to 60 characters; the short description the agent writes for a command, as a step; and the name of a file a tool reads or writes, without its folder, as a step. A prompt that starts with `/` or `!` titles nothing. The rest of the prompt, the path of a file, the other input of tools and what tools print are never shown. The text of a command, the change a tool would make to a file and a plan show only in the panel of the permission request that asks for them, while it waits: see "What a request shows" below; today only the Claude Code adapter sends them. See [decisions/names.md](decisions/names.md), [decisions/hooks.md](decisions/hooks.md) and [decisions/socket.md](decisions/socket.md) |
| Claude Code | Where a session runs, read by the hook of each prompt as it runs: the terminal device and the identifiers of the processes above the hook, from `/bin/ps`, and the variables that terminal programs and multiplexers set, `TERM_PROGRAM`, `__CFBundleIdentifier`, `ITERM_SESSION_ID`, `TMUX`, `TMUX_PANE`, `WEZTERM_PANE`, `WEZTERM_UNIX_SOCKET`, `KITTY_WINDOW_ID`, `KITTY_LISTEN_ON`, `ZELLIJ`, `ZELLIJ_SESSION_NAME`, `ZELLIJ_PANE_ID`, `CMUX_SURFACE_ID` and `ZED_TERM` | Each value is posted to the socket only when it is short and of plain characters, and checked again by the adapter and by Blossom. Blossom keeps it in memory with the session, shows it nowhere, writes it nowhere, and uses it only to bring the terminal of the session forward when you ask. See [decisions/place.md](decisions/place.md) |
| Claude Code | The end of the file of a session, its transcript in `~/.claude/projects`, at most its last 64 KiB, while the session works and its hooks are quiet | Only to know whether you interrupted the turn with `esc`, which sends no hook. Nothing read is kept, logged, sent to Blossom or shown; the adapter keeps a yes or a no. See [decisions/hooks.md](decisions/hooks.md#the-exception-the-end-of-the-transcript-after-esc) |
| Codex | The end of the transcript the last hook of Codex named, at most its last MiB, when Blossom asks for the limits of the plan: once a minute while peek or detail shows Codex, or after a turn while the warning at a plan limit is on | Only the last `token_count` with limits is read: the share of each window, its length and when it resets. Nothing else of the transcript is kept, logged or sent to Blossom. No network |
| Claude Code, plan limits | Nothing on disk: with "Start command lines to read limits" on, off by default, the adapter starts your `claude` and asks it for the limits of your plan | That `claude` runs as you, with your account, and asks Anthropic over the network; the request it answers is marked experimental by its authors. It keeps no session, has no tools and runs no hooks, Blossom's or yours, except managed ones. Blossom keeps only the share, the length and the reset of the five hour and weekly windows. It is ended 90 seconds after the last reading. See [roadmap/limits.md](roadmap/limits.md) |
| Copilot CLI | Nothing but the payload of its hooks, which each hook posts whole, your prompt and the output of tools included | The adapter keeps the identifier of the session, the title taken from the prompt, the name of the tool and the words of its step, the folder, the type of a notification, whether the event comes from a subagent and whether an error recovers, and drops the rest. It never reads `~/.copilot`, its session files included; see [roadmap/copilot.md](roadmap/copilot.md) |
| Antigravity CLI | Nothing but the payload of its hooks, which each hook posts whole, your prompt and the arguments of tools included | The adapter keeps the identifier of the conversation, the title taken from the prompt, the name of the tool, its identifier and the words of its step, the folder, and whether it failed, and drops the rest. It never reads `~/.gemini`, its transcripts and artifacts included; see [roadmap/antigravity.md](roadmap/antigravity.md) |
| Grok Build | Nothing but the payload of its hooks, which each hook posts whole, your prompt and the output of tools included | The adapter keeps the identifier of the session, of the turn and of the call, the title taken from the prompt, the name of the tool and the words of its step, the folder, the type of a notification, the identifier of a subagent, whether the event comes from one and the reason of a stop, and drops the rest. It never reads `~/.grok`, its session files included; see [roadmap/grok.md](roadmap/grok.md) |
| Kiro CLI | Nothing but the payload of its hooks, which each hook posts whole, your prompt and the output of tools included | The adapter keeps the identifier of the session, the title taken from the prompt, the name and the input of the tool, whether it failed and the folder; the input only to pair a permission request with the call that ran, until the turn ends. It never reads `~/.kiro`; see [roadmap/kiro.md](roadmap/kiro.md) |
| OpenCode | The events of OpenCode's own background service, on the loopback, with the password OpenCode keeps for it | The title of a session is its branch or its folder, never your prompt or the title OpenCode generates from it |
| GitHub Actions | The runs and jobs of the repositories you name, through your own `gh` | It writes nothing to GitHub; see [decisions/actions.md](decisions/actions.md) |

**Repositories.** To name a session after its repository and its branch, the adapters of Claude Code, Codex, Gemini CLI, the Cursor CLI, Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI and OpenCode read, in the folder the session works in or the first folder above it with a `.git`, short of the home folder: the `.git` file of a worktree, which points to its folder in the repository, the `commondir` there, and `HEAD`, each 4 KiB at most, without following a link. That gives the name of the folder of the repository and the current branch, or the short hash of a detached `HEAD`. They run no `git` and no other program, and read no other file of the repository, no configuration, no remote and no commit. They read again at an event of the session, at most once every five seconds. The names stay in the memory of the adapter and of Blossom, are shown in the notch, and leave the Mac never.

A permission request shows what the agent asks to do, such as the command it wants to run, because that is what you answer.

## What a request shows

A permission request may also say what it would do, and a question may take an answer you type. This is the only place where Blossom shows the text of a command or the content of a file:

- **What it shows.** The text of a command the agent would run; the change it would make to a file, the text before and after, with the name of the file and never its folder; or the plan it asks you to approve, in Markdown. At most 65,536 characters, 2,000 lines and 1,000 characters on a line; past that it is cut and says so. Characters that act or reorder text are shown by their code.
- **Where.** Only in the panel of that request. Never in peek, the command bar, detail, live, a toast or the menu.
- **For how long.** Only while the request waits. When it is answered, cancelled or withdrawn, or its session or its adapter goes, Blossom drops it from memory.
- **Where it goes.** Nowhere. It stays in the memory of Blossom on this Mac: never in `configuration.json` or `state.json`, never in a file of its own, never in the diagnostic of About, never on the network.
- **Turning it off.** "Show what a request would do", in Settings > General, is on until you turn it off. Off, Blossom drops what a request would do the moment it arrives, and from every request that waits; the panel then shows the title alone, as the agent wrote it.
- **What it opens.** Nothing. A link in a plan is drawn as its text and cannot be opened from the panel, and an image as its alternative text: Blossom loads nothing an agent names.
- **What you type.** A note you write for the agent when you answer a request, such as why a plan should change, and an answer you type to a question, go to the adapter that asked and from it to the agent, 8 KiB at most, and are not kept. Blossom sends a note only when the adapter offered an option that takes one. The field turns off the corrections, completions and inline predictions of macOS; dictation and the writing tools of macOS stay available as in any text field, and what they do with your words is Apple's, under its terms.

The adapter decides what it sends. Today only the Claude Code adapter sends it: the command of `Bash`, the change of `Edit` and `Write`, and the plan of `ExitPlanMode`. See [decisions/content.md](decisions/content.md).

**Plugins.** A plugin reads only the paths and the folders you granted it, and only while it is on. The `usage` plugin of this repository, for example, reads the logs Claude Code writes in `~/.claude/projects` and `~/.config/claude/projects`, once you turn on its files, and keeps only token counts, times and the name of each project's folder; see [its README](../plugins/usage/README.md).

## What it keeps

| What | Where | Holds |
|---|---|---|
| The configuration | `configuration.json`, above | The adapters and their commands or packages, the agents you turned acting on for, your preferences, which plugins are on, what you granted each, their settings and the folders you chose |
| What belongs to this Mac | `state.json`, next to the configuration file | The highest sequence of a catalog index it accepted, its digest, the revocations it listed and the digests of the packages installed from it; and, for each plugin of version 2 that set one, the moment of its alarm and the text it keeps, 4096 bytes at most, written by the plugin and deleted with it; see [roadmap/dotfiles.md](roadmap/dotfiles.md) and [decisions/alerts.md](decisions/alerts.md) |
| Plugins | The folder `plugins` | The modules you added |
| Sockets | One folder per hook adapter, mode `0700` | Nothing at rest; the socket only carries the hooks of a running session |
| Tokens | The Keychain, one item per plugin and host, service `Blossom plugin credential` | The token, on this Mac only, never synchronized; see [decisions/credentials.md](decisions/credentials.md) |
| Opening at login | The login items of macOS | Only after you turn it on |
| Copies of hooks files | `~/Library/Application Support/Blossom/backups/<tool>/`, mode `0700`, one file per write, mode `0600` | The bytes of a tool's hooks file as they were before each time Blossom wrote it; never overwritten, and deleted only when you remove Blossom with `--remove-backups` |
| Hooks in your tools | The hooks file of each tool you connected | Blossom's own entries, which post to its socket; see [decisions/connecting.md](decisions/connecting.md) |
| What Sparkle keeps | `~/Library/Preferences/dev.blossom.macos.plist`, `~/Library/Caches/dev.blossom.macos` and `~/Library/HTTPStorages/dev.blossom.macos`, written by Sparkle and the system for a release build that checked for updates | Whether to check automatically and when it last checked, an update while it downloads and installs, and what the system keeps of the requests to the feed. `--uninstall` leaves them; `brew uninstall --zap` moves them to the Trash |

Sessions and where each runs, the titles you give sessions in peek, requests and what each would do, the notes and answers you type, steps, the limits of plans, what agents print, the messages you queue for a session and what plugins answer live in memory and are gone when Blossom quits, except the alarm and the text a plugin of version 2 keeps, above. A plugin decides what goes in its text; Blossom never reads it, only keeps it and gives it back to that plugin. Blossom writes no log file of its own. A token never enters the state, the configuration or a report: plugins do not see it, Blossom adds it to the request.

## Diagnostics

Settings > About shows a short text for reports of problems and a button that copies it: the version, the commit and the identity of the build, the version of macOS, the model of the Mac, and for each adapter and plugin its identifier, its origin, its version or digest and whether it runs. It never holds a path, a name of a project, a branch, a title of a session, a step, what an agent did, what a request would do, where a session runs, a setting or a token, which a test of the core checks, and an adapter of your own appears only as `own`. What the preview shows is exactly what is copied, and Blossom sends it nowhere: you paste it where you choose.

## Every connection it can make

| Connection | To | When | Carries |
|---|---|---|---|
| The catalog | `https://galfrevn.github.io/blossom/`, GitHub Pages of this repository, or the address `BLOSSOM_CATALOG` names | Only when you open the catalog in settings, press Check the catalog or Refresh, and when you add a plugin or install or update an adapter from it; never by itself | `GET` of `index.json` and `index.sig`, then of the files of what you add, with no cookie, no identifier and a fixed user agent; GitHub sees the address of your Mac, as any site does, and its terms apply to what it logs; see [decisions/catalog.md](decisions/catalog.md). The catalog serves plugins and adapters: a plugin runs in a sandbox, an adapter runs as you, outside the sandbox |
| Plugins | Only the hosts the plugin asks for and you granted, over `https` on port 443, or `localhost` when granted | When the plugin is asked for its indicator, its panel or a command | What the plugin sends; posting needs its own grant, and a token another; see [decisions/permissions.md](decisions/permissions.md) and [decisions/sending.md](decisions/sending.md) |
| Adapters | Whatever the adapter reaches, as you | While it runs | The GitHub Actions adapter asks GitHub through `gh` every sixty seconds; the hook adapters use only their local socket; OpenCode's uses only the loopback. With "Start command lines to read limits" on, which it is not until you turn it on, the Claude Code adapter starts your `claude`, which asks Anthropic for the limits of your plan with your account: at most once a minute while peek or detail shows Claude Code, and after a turn, at most every five minutes, while the warning at a plan limit is on |
| Links | Your browser | When you open a page from a panel | Blossom hands the address to macOS |
| A terminal | The application of the terminal a session runs in | When you ask Blossom to go to that terminal | Blossom asks macOS to open that application, by the identifier its hook found; no address, no document and nothing else |
| Updates | `https://github.com/galfrevn/blossom/releases/latest/download/appcast.xml`, the feed of the latest release, which GitHub redirects to the servers of its release files; then the archive of that release, from the same place | When you press Check for Updates… in Settings > About, and once a day while "Check for updates automatically" is on, which it is not until you turn it on; the archive only when you accept an update. Never in a development build, in a build without the key of the maintainer, or while Blossom runs from where it cannot replace itself | A plain request with the user agent of Sparkle, which names Blossom, its version and Sparkle's; no profile of the system, since Blossom does not turn it on, no identifier and no cookie. GitHub sees the address of your Mac, as for any download. See [roadmap/distribution.md](roadmap/distribution.md#updates) |

The catalog is published to that address by continuous integration whenever a change to a plugin or an adapter is merged; until the first publication, Blossom says that nothing is published yet. Updates wait for the maintainer's key: until it is in the build, About says the build has no key to check updates with, and Blossom checks for nothing.

## Connecting a tool

An adapter is a program that runs as you, outside any sandbox, with your rights: it can read and write what you can, and reach the network. Blossom starts the adapters listed in its configuration and nothing else. Those of this repository are included with Blossom; updates of them and adapters of others come only from the signed catalog, when you press Install or Update, and run outside the sandbox like the rest; one of your own you add by its command. Treat adding an adapter like installing any command line tool.

To report sessions, the adapters of Claude Code, Codex, Gemini CLI, the Cursor CLI, Copilot CLI, Antigravity CLI, Grok Build and Kiro CLI need hooks in the configuration of the tool. For Copilot CLI that is a file of Blossom's own, `~/.copilot/hooks/blossom.json`, which Copilot CLI reads with the other files of its hooks folder; Blossom does not touch `~/.copilot/settings.json` or any other file of `~/.copilot`, and Disconnect leaves the file with `{"version": 1}` alone in it. For Antigravity CLI it is the key `blossom` of `~/.gemini/config/hooks.json`, a file the Antigravity app and IDE read too, added after your hooks; Blossom does not touch `~/.gemini/settings.json` for it, and Disconnect takes out that key alone. For Grok Build it is `~/.grok/hooks/blossom.json`, read with the other files of its hooks folder; Blossom touches no other file of `~/.grok`, and Disconnect leaves `{}` in the file. For Kiro CLI it is `~/.kiro/hooks/blossom.json` in the same way, which Disconnect leaves with `{"version": "v1", "hooks": []}`; no other file of `~/.kiro` is touched. Blossom writes them there only when you connect the tool: "Continue" on the agents step of the introduction, for the tools checked there, or the switch, Repair or Try again in Settings > Agents. The hooks are those of the adapter that runs for that tool, the one included or a newer one you installed from the catalog, never a package placed by hand in Blossom's folder. It writes only its own entries, after yours, and leaves alone a file it cannot read as plain JSON, one that is read-only, a link to nothing and one with other hard links. Before each write it keeps a copy of the file, above, and it puts the new content in place in one rename. OpenCode and GitHub Actions need nothing written. Which file and which entries for each tool is in [decisions/connecting.md](decisions/connecting.md); the guide of each adapter also says how to add or take out the hooks by hand.

## Acting on a session

Blossom can ask an agent to act: continue a session with what you typed, stop the turn it works on, start a session in a folder you chose, or close a session Blossom started. It does it only for an agent whose adapter declares it can, and only after you turn acting on for that agent; it is off for every agent until you do. None of the adapters of this repository for a real agent declares it yet, so today only the mock adapter can be acted on.

When it is on:

- A prompt leaves Blossom only from what you type or pick in the notch. The text of a plugin, a run of CI, another adapter or what an agent printed never becomes a prompt by itself.
- A new session starts only in a folder you chose, after Blossom checks that it exists and is neither `/` nor your home folder.
- What you type goes to the adapter of that agent, and from there to the agent, which sends it to its vendor as you, with your sign-in, plan or keys. Each reply and each new session costs what the agent costs you. Blossom repeats nothing by itself.
- Blossom never reads, passes or keeps a credential of an agent. It asks the program you signed in to.
- An agent Blossom starts runs in the process group of its adapter and ends with it, when Blossom quits at the latest.

Blossom never types into your terminal, never edits a file by itself, and never closes a session it did not start.

## Removing it

Quit Blossom and run, in a terminal:

```sh
/Applications/Blossom.app/Contents/MacOS/Blossom --uninstall
```

It lists what it will remove and asks before it removes anything: Blossom's hooks from the file of each tool, taken out the way Disconnect takes them out, with a copy first; everything in `~/Library/Application Support/Blossom`; the tokens of plugins in the Keychain; the login item; and the app, which goes to the Trash. It keeps the copies of the hooks files in `~/Library/Application Support/Blossom/backups` unless you run `Blossom --uninstall --remove-backups`, and it leaves alone a file of a tool it cannot change safely, saying which, so you take its hooks out as its adapter's guide says. Why it works this way is in [decisions/removal.md](decisions/removal.md).
