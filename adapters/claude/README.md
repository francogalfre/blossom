# Claude Code adapter

Shows the sessions of Claude Code in the notch and lets you answer its permission requests from Blossom.
Claude Code reports through hooks: each hook posts its event with `curl` to a Unix socket in your own folder, `~/Library/Application Support/Blossom/claude/socket`, where this adapter listens. Blossom launches the adapter.
A headless run, such as `claude -p`, does not report: its hooks end before they post anything.
The hooks are an entry in a Claude Code settings file. You can pass that file to one session, or install its hooks for every session.

You need:

- Blossom. It includes this adapter and the Bun that runs it; from a clone, `bun run build` makes one.
- Claude Code. Tested on 2.1.333; hook payloads are not versioned, so a later version may differ.
- `curl`, which every hook runs as `/usr/bin/curl -q`. macOS ships it.
- `jq`, only to install or remove the hooks by hand.

How it is built, and what was tested, is in [../../documentation/roadmap/adapter.md](../../documentation/roadmap/adapter.md).

## Connect from Blossom

The quickest way. Blossom finds Claude Code on your Mac, and connecting it is one click: "Continue" on the second step of the introduction, with Claude Code checked, or its switch in Settings > Agents. Blossom then adds this adapter to its configuration, starts it, and puts the hooks of `adapters/claude/settings.json` in `~/.claude/settings.json`, after the hooks you already have. Nothing of yours changes, and a file that does not exist is created with the hooks alone.

Before it writes over the file, Blossom keeps a copy of it in `~/Library/Application Support/Blossom/backups/claude/`, named after the moment in UTC. It writes the new content to a file next to yours and moves it into place, so a failure halfway leaves your file as it was; a symbolic link stays a link. A file that is not plain JSON, such as one with comments, or that is read-only, Blossom leaves alone and says why in its row. Claude Code runs the hooks only in folders you trusted in it, which the row reminds you of. "Repair" in the row puts the hooks back when they are missing or not the ones this Blossom installs. "Disconnect", shown while the agent is off, takes the adapter out of Blossom and its hooks out of the file, and nothing else. What Blossom writes and why is in [the decision](../../documentation/decisions/connecting.md).

## Run Blossom with the adapter

From the root of the clone:

```sh
bun install && bun run bootstrap && bun run build
BLOSSOM_CONFIGURATION=adapters/claude/configuration.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

`bootstrap` installs the toolchain the build needs; see [../../documentation/contributing.md](../../documentation/contributing.md).

The notch shows nothing until a session of Claude Code reports. Run one Blossom at a time: the adapter holds the socket, and the adapter of a second Blossom logs `cannot listen for the hooks of claude code` and exits.

### From Finder

An app opened from Finder reads `~/Library/Application Support/Blossom/configuration.json`. Name the adapter by its package, which Blossom includes, so neither a path nor Bun is needed:

```json
{ "adapters": [{ "package": "claude" }] }
```

If the file already exists, add the adapter to its `adapters` list instead. Then open `apps/macos/build/Build/Products/Debug/Blossom.app`. The adapter runs from inside the app, so moving or updating the app changes nothing in the file; how Blossom finds a package is in [`../../documentation/architecture/adapters.md`](../../documentation/architecture/adapters.md).

## Try it in one session

Nothing is installed. With Blossom running, start Claude Code in any project with the hooks of the adapter:

```sh
claude --settings "<absolute path of the clone>/adapters/claude/settings.json"
```

The documentation of Claude Code says the hooks of a settings file do not run until the trust dialog of the folder is accepted, so nothing shows before that.

What you should see:

- Nothing when the session opens. The Claude Code tile appears next to the notch with the first prompt. After `/clear` the tile is gone until the next prompt.
- The session named after the first line of that prompt, after the repository of the folder, `blossom · Fix the flaky notch tests`, with its branch beside it in peek. Two or more sessions of one repository, its worktrees included, stack in one row, `blossom · 3 sessions`. Outside a repository the folder takes the place of the repository.
- No badge while it works. While it is the only session working the notch is wider, and it says what the tool in use does, such as `Run the tests` for a command Claude Code described that way or `Edit reducer.rs`, for as long as that tool runs; between tools it says the name of the session.
- The green badge when a turn ends.
- In its detail, opened from peek: the branch as a chip under the header, and one step per tool the session used in its turn, saying what it does, each with its time. While a subagent runs, its row of peek says how many.
- A permission request in the request panel when Claude Code asks before using a tool: what it wants to run, with Allow, Reject and, when Claude Code suggests a rule for it, Always. Control characters, line breaks and reordering characters are shown as their escapes, such as `\n`. Blank-looking characters and a literal backslash are not, and a long command can end below what the panel shows. For `Bash`, `Edit` and `Write` the request also carries what the call would do, the command, the old and new text of an edit or the content of a write, for the panel to show once it draws it, unless "Show what a request would do" is off.
- A plan to approve, when Claude Code leaves plan mode: "Leave plan mode and start on this plan", with the plan in Markdown, Approve and Keep planning.
- The tile gone when the session closes.

## Install by hand

For a clone without the app, or a settings file Blossom leaves alone. The `hooks` of `adapters/claude/settings.json` go into your `~/.claude/settings.json`, next to the hooks you already have. The commands below write a new file, and you put its content in place.

If `~/.claude/settings.json` does not exist, there is nothing to merge. Copy the file of the adapter and stop here. The copy never overwrites a file that is there:

```sh
mkdir -p ~/.claude && cp -n adapters/claude/settings.json ~/.claude/settings.json
```

Otherwise, from the root of the clone, write the merged settings to a new file. Each hook of the adapter is added after the hooks you have for the same event; nothing of yours changes.

```sh
jq -n --slurpfile user ~/.claude/settings.json --slurpfile blossom adapters/claude/settings.json '
  ($user[0] // {}) | .hooks = reduce ($blossom[0].hooks | to_entries[]) as $event
    (.hooks // {}; .[$event.key] += $event.value)
' > ~/.claude/settings.merged.json
```

If `jq` printed an error, stop: your settings are not valid JSON and the new file is empty. Otherwise review it. The only differences are added hooks that name the socket:

```sh
diff <(jq -S . ~/.claude/settings.json) <(jq -S . ~/.claude/settings.merged.json)
```

Keep a copy of your settings and put the new content in place. A backup that already exists is kept, so the first one survives. The second line does nothing when the new file is empty or not valid JSON, and it replaces the content of your file, not the file: a symbolic link and the mode of the file stay as they are.

```sh
cp -n ~/.claude/settings.json ~/.claude/settings.backup.json
jq -e . ~/.claude/settings.merged.json > /dev/null && cp ~/.claude/settings.merged.json ~/.claude/settings.json && rm ~/.claude/settings.merged.json
```

Install once. Running the commands again adds every hook a second time; remove first. Remove first too when the hooks of an earlier version of this file are installed: they stay next to the new ones, and they still report headless runs.

A session started after that reports to Blossom, from its first prompt on. The documentation of Claude Code says a session that is already running picks up hooks added to a settings file; that is not tried by hand.

## Remove by hand

After an install by hand; after connecting from Blossom, Disconnect does it, and removing Blossom takes out the hooks of every tool, see [Removing it](../../documentation/privacy.md#removing-it). Write your settings without the hooks of the adapter to a new file. The command drops the hooks whose command names the socket, and whatever they leave empty. Every other hook stays as it is.

```sh
jq '
  def blossom: (.command // "") | contains("Application Support/Blossom/claude/socket");
  def only(entries): length > 0 and all(.[]; entries);
  del(.hooks | select(only(only(.hooks | only(blossom)))))
  | del(.hooks[]? | select(only(.hooks | only(blossom))))
  | del(.hooks[]?[]? | select(.hooks | only(blossom)))
  | del(.hooks[]?[]?.hooks[]? | select(blossom))
' ~/.claude/settings.json > ~/.claude/settings.cleaned.json
```

Review it and put the new content in place, as when installing. The line that keeps a copy does nothing after an install made with the commands above: the backup is the one from before installing, and it is never overwritten.

```sh
diff <(jq -S . ~/.claude/settings.json) <(jq -S . ~/.claude/settings.cleaned.json)
cp -n ~/.claude/settings.json ~/.claude/settings.backup.json
jq -e . ~/.claude/settings.cleaned.json > /dev/null && cp ~/.claude/settings.cleaned.json ~/.claude/settings.json && rm ~/.claude/settings.cleaned.json
```

Check that nothing is left. This prints `0`:

```sh
grep -c 'Blossom/claude/socket' ~/.claude/settings.json
```

The command above removes the hooks as the adapter ships them, and as it shipped them before: when a session reported as soon as it opened and headless runs reported too, and when the hooks did not name the process of Claude Code. With any other count, a hook that names the socket was changed by hand and stayed: take it out yourself.

A session that got the hooks from `--settings` has nothing to remove.

Hooks installed from the earlier version of the adapter, which listened on port `47821`, do not name the socket, and Blossom no longer listens on that port. A process of any user of the Mac that takes the port receives what those hooks post, and it can also answer them: Claude Code reads the JSON response of an HTTP hook, the decision of a `PreToolUse` hook included, which can allow a tool. That is why they must be removed: run the same commands with `def blossom: (.url // .command // "") | contains("127.0.0.1:47821");` as the second line of the first.

## What to know

- **Auto mode shows no request.** In the auto permission mode Claude Code decides by itself and asks nothing, so Blossom has nothing to show. The same holds whenever a rule or the mode already settles a call. Start a session with `--permission-mode default` to see a request.
- **Always is for the session.** It adds the rule Claude Code suggested, for that session only. The panel shows the command, not the rule, and the rule may be a pattern wider than that one command. The option is there only when every rule Claude Code suggests names one tool and says what it allows, with more than wildcards. Nothing is written to any settings file, and the next session asks again.
- **A minute to answer.** A request not answered in Blossom within sixty seconds is withdrawn, and Claude Code then decides by itself. The dialog of the terminal is expected to take over; that is not tried by hand.
- **Answering in the terminal.** Claude Code may not tell the adapter that you answered there. The request leaves the panel when the tool finishes or its batch ends, or after sixty seconds at the latest, when the hook gives up. A request you deny in the terminal may stay in the panel until then.
- **Questions are answered in Blossom too.** When Claude Code asks one to four questions with options to pick one from, Blossom asks them together, and the terminal asks at the same time: whichever you answer first wins. The answer from Blossom is the label of the option, exactly as if you had picked it in the terminal, or the text you typed, as "Type something" does there. Blossom does not show the description of an option, and the panel takes neither several questions nor a typed answer until it draws a field for them: answer those in the terminal. A question that takes several options stays in Claude Code: the session shows that it needs you, and you answer there. As for a permission, a question not answered in Blossom within sixty seconds leaves the panel, and the terminal keeps asking.
- **A plan is approved in Blossom too.** When Claude Code presents a plan with `ExitPlanMode`, Blossom asks for it as a request, with the plan in Markdown, while the terminal shows its own dialog. Approve allows the call as Claude Code sent it. Keep planning denies it with the note you type, or with "Keep planning: the plan was not approved in Blossom.", which Claude Code gives the model. That Claude Code then stays in plan mode, and which mode an approved plan leaves it in, was not tried against a real Claude Code.
- **The hook of a prompt finds the terminal of its session.** Before it posts, it walks up its processes with `/bin/ps`, sixteen at most, for the terminal device and the processes above it, and reads the variables terminal programs and multiplexers set, such as `TERM_PROGRAM`, `__CFBundleIdentifier`, `TMUX_PANE` and `KITTY_WINDOW_ID`. It sends each one in a header only when it is short and of plain characters, and Blossom keeps it in memory, shows it nowhere, and uses it to bring that terminal forward when you ask. It adds about 50 ms to a prompt, and to no other hook. Hooks connected before this version need Repair in Settings > Agents.
- **Without Blossom, Claude Code works as before.** With Blossom closed nothing listens on the socket. Each hook gives up at once, prints nothing and ends without an error, so the session goes on and Claude Code decides every permission by itself. That holds too when a Blossom that was killed left its socket behind.
- **A permission is never allowed by default.** The hook of a permission request prints what the adapter answered and nothing else. With Blossom closed, the adapter gone, no answer within the minute or any other failure, it prints nothing, which Claude Code reads as no decision. The commands name `/bin/test`, `/usr/bin/curl` and `/usr/bin/true` in full, so neither a program earlier in the `PATH` nor a shell function of the same name runs in their place, and ignore the curl configuration of the user. They still trust the environment Claude Code was started in: whoever sets that can already run anything in a hook.
- **The hooks ignore your curl configuration.** Every command runs `/usr/bin/curl -q`, and `-q` keeps `curl` from reading `~/.curlrc`, `~/.config/curlrc` and the files that `CURL_HOME` and `XDG_CONFIG_HOME` point at. Without it a line of such a file, a `write-out` for example, is printed by every hook, also with nothing listening, and Claude Code reads what a hook prints as its decision: a configuration file could allow a tool. Nothing you set there applies to the hooks, which only talk to the socket.
- **A Blossom that does not answer costs time.** When the adapter is alive but does not answer, with Blossom suspended for example, every event waits one second and a permission request sixty, and none ends in a decision. Those are the bounds of the hooks.
- **Every event runs `curl`.** A hook is a short process, and Claude Code waits for it: about 8 milliseconds per event on an idle Apple M3 Pro, and about 27 on a busy one.
- **Headless runs do not report.** A run of `claude -p` started from a terminal never reaches Blossom: it shows no tile, raises no request, and a call it would deny is denied at once, as without Blossom. Only a run that reports `sdk-cli` is skipped; a program that drives Claude Code through the Agent SDK may report another value, and then it still shows. So does a `claude -p` started from inside a session of an app that sets its own value: it inherits that value. Every command tests it first, with `/bin/test "${CLAUDE_CODE_ENTRYPOINT-}" = sdk-cli ||`, and Claude Code sets that variable to `sdk-cli` for the hooks of a headless run, so the hook ends there, before `curl` starts. It still costs a short process per event: 5 to 12 milliseconds in the run it was measured in.
- **The desktop app and the IDE extensions are not tried by hand.** A session in the terminal reported `cli`, in one try. The documentation of Claude Code lists `claude-desktop` and `claude-vscode` for the other two. Claude Code keeps such a value when it is started with it, which was tested with `claude --init-only` and `claude -p`; that the apps set it was not. If one of them reports `sdk-cli`, its sessions do not show. Check 11 below finds out.
- **A session whose Claude Code was killed leaves within seconds.** A Claude Code that is killed or crashes cannot say that its session ended. So every command names a process, in the header `Blossom-Process`: the process identifier Claude Code gives its hooks in `CLAUDE_PID` when that is only digits, ten at most, or else the parent of the shell that runs the hook. Anything else in that variable is not used: a value with line breaks would otherwise reach the request and could replace the payload the adapter reads. Every five seconds the adapter asks the system whether the process the session last named still exists. A session whose process is gone leaves the notch, and its pending requests with it. The header prints nothing, and the adapter takes it only when it is a positive integer. In headless runs on 2.1.332 and 2.1.333 `CLAUDE_PID` was the process of Claude Code itself. An interactive session, the desktop app and the IDE extensions are not tried by hand: check 12 below does it. The limits:
  - If the system has already given the identifier to another process, the session stays until that one ends too.
  - A hook that runs through a wrapper, as with `CLAUDE_CODE_SHELL_PREFIX`, names the wrapper when Claude Code gives no `CLAUDE_PID`. The wrapper ends with the hook, so the tile leaves within five seconds of each event and comes back with the next.
  - With two Claude Code processes on one session, as after resuming it in a second terminal, the last one to report is the one watched. When it dies the session leaves while the other still runs, and comes back with the next event of the other.
  - Hooks installed before they named a process still work, but a session of theirs that is killed stays until Blossom restarts: remove them and install again.
- **Done waits a second after a subagent.** When a background subagent finishes before its turn does, Claude Code ends the turn and at once starts another by itself, to read what the subagent reported. So that the session is done once and not twice, the green badge of a turn in which a subagent finished comes one second after the turn ends, and not at all if the session goes on working. The wait is for any subagent that finished in the turn; one that runs in the foreground is not tried by hand, and its turn may simply be done a second late. A turn without subagents is done at once.
- **The name comes from the first prompt and the repository.** The title is the first line of the first prompt that has a letter, cleaned and cut to 60 characters at a word; a prompt that starts with `/` or `!`, or is a path alone, titles nothing, and the next one is waited for. The title then stays: later prompts do not change it. The project is the repository the folder of the session belongs to, the main one also in a linked worktree, and the branch rides beside the title, or is the title before a prompt gives one. To know them the adapter reads `HEAD`, `commondir` and the `.git` file of a worktree, and runs no program; it reads again at an event of the session, at most once every five seconds, so a branch created during the session shows within seconds of its next event. Outside a repository the folder is the project, or the title before a prompt. The rest of the prompt is dropped as it arrives. See [../../documentation/decisions/names.md](../../documentation/decisions/names.md).
- **What detail shows comes from the hooks.** The context is the branch. A step is one call of a tool of the session itself, saying what it does and never showing what it holds: the description Claude Code wrote for a command, or `Running a command`, never the command; the verb and the name of a file, `Edit reducer.rs`, never its folder or its content; the description of a subagent; a label for any other tool, such as `Searching the code`, `Waiting for background work` for `Yield` or `Using linear` for a tool of an MCP server. A step is in progress from `PreToolUse`, completed with `PostToolUse` and failed with `PostToolUseFailure`. A call that never reports, such as one rejected in Blossom, is failed when its batch ends, when the turn stops or fails, or when Claude Code says it is idle; a call interrupted with `esc` fails when the adapter finds the interruption, below, and a prompt typed before that runs in the same turn, so its steps follow the ones before. A call failed at idle stays failed if it runs later. The calls of subagents are not steps, as they are not the activity of live. A prompt after the session was done or failed starts the steps again; the turn Claude Code starts by itself after a subagent reports keeps them. The last fifty calls of a turn are kept, and the words of a step are cut to 80 characters, and the host cleans and cuts them again. The adapter sends no output: the hooks carry what a tool printed, and the notch does not show it. See [../../documentation/decisions/hooks.md](../../documentation/decisions/hooks.md).
- **Subagents are counted from their start to their stop.** `SubagentStart` with an `agent_type` adds one, `SubagentStop` of that same `agent_id` takes it away, and the agents of Claude Code itself, which have none, such as the one `/compact` starts, are not counted. A stop without a start changes nothing. A `Stop` of the session that lists no running subagent, and a failed turn, forget every subagent left, so one that was killed and never stopped is not counted past such a stop; while another subagent still runs, and after a turn interrupted with `esc`, which sends no `Stop`, it stays counted. Not tried by hand in an interactive session; check 14 below.
- **A turn interrupted with `esc` is done within about ten seconds.** Claude Code sends no hook when you interrupt a turn, and writes one line in the transcript of the session instead. So the adapter looks at the end of that file, and only there: while a session works or waits for you, after five seconds without any hook of it, every five seconds and only when the file grew, the last 64 KiB at most, for one second at most. It takes the file only when its path is `~/.claude/projects/<folder>/<session>.jsonl` of that same session, and not when a link is anywhere below `projects`, or the file is a pipe, a file of another user or a file with a second name. A file it cannot read is not tried again until the session reports. It looks for one thing: whether the last message is the mark Claude Code writes for an interruption. What it reads is not kept, logged, sent to Blossom or shown. Then the session is done, as after Claude Code says it is idle, with its toast, its calls in progress failed, and its pending request or question withdrawn. A session started with `CLAUDE_CONFIG_DIR` keeps its transcripts elsewhere and still waits for idle. See [the decision](../../documentation/decisions/hooks.md#the-exception-the-end-of-the-transcript-after-esc).
- **A session shows up when it starts working.** An open session with nothing typed shows nothing. After `/clear` the tile leaves and comes back with the next prompt. A resumed session comes back with its next prompt, and a session that was already working when Blossom started with its next event.
- **The socket is yours alone.** It lives in a folder only your user can open, and the adapter refuses to start when that folder is a symbolic link or belongs to someone else. Another user of the Mac can neither post events nor take the place of the adapter. A process that runs as you still can: it can show a request that no session raised, withdraw a real one or, by listening on the socket while Blossom is closed, read every hook payload and answer a permission request with allow. That is the trust your own Claude Code settings file already has: such a process can also rewrite `~/.claude/settings.json`. See the known gaps in [../../documentation/roadmap/README.md](../../documentation/roadmap/README.md#known-gaps) and the decision in [../../documentation/decisions/socket.md](../../documentation/decisions/socket.md).
- **The hooks find the socket through `$HOME`.** The adapter derives the same path from the home folder of the user. A session started with another `HOME` does not report, and works as without Blossom.
- **The Cursor CLI runs these hooks too.** `cursor-agent` also runs the hooks of `~/.claude/settings.json`, on events of its own names and with payloads of its own shape, your prompts and the input and output of its tools included. Installed here, the hooks post them to the socket of this adapter, which starts and changes nothing for an event it does not know, and neither keeps nor logs what it carries. A process that took the socket while Blossom is closed would read them; see [../cursor/README.md](../cursor/README.md). If that matters to you, keep these hooks out of `~/.claude/settings.json` on a Mac where you run `cursor-agent`.
- **Devin CLI, Grok Build and Trae skip these hooks.** Devin CLI and Grok Build run the hooks of `~/.claude/settings.json` by default, and Trae does once you turn on its import of Claude Code hooks. Every command tests, right after a headless run, whether `GROK_HOOK_EVENT`, `DEVIN_PROJECT_DIR` or `TRAE_PROJECT_DIR` has a value, the variables those agents document for their own hooks, with `/bin/test -n "${GROK_HOOK_EVENT-}${DEVIN_PROJECT_DIR-}${TRAE_PROJECT_DIR-}" ||`. If one has, the hook ends there, before `curl`: it prints nothing and exits 0, and that agent goes on as without Blossom, its permission requests never held. The adapter also takes a payload only when it carries `transcript_path` as text, which Claude Code sends with every event and none of those agents documents: anything else starts and changes nothing, and a permission request without it is answered at once with nothing. A session of Claude Code started from a shell where one of those variables has a value does not show: unset it. None of this was tried with a real agent; check 19 below. The sources are in [../../documentation/roadmap/adapter.md](../../documentation/roadmap/adapter.md#other-agents-that-run-these-hooks).
- **Qoder CLI and Qwen Code do not run these hooks.** Both copied their format but read only their own settings, and each has an adapter of its own; see [../../documentation/roadmap/adapter.md](../../documentation/roadmap/adapter.md#other-agents-that-run-these-hooks).
- **Hooks installed before that guard post the events of those agents.** Settings > Agents says that its hooks are not the ones this Blossom installs; press Repair. Installed by hand, remove them and install them again.

## Plan limits

The adapter offers the limits of the plan, the five hour and weekly windows. It reads them only when Blossom asks, and Blossom asks only while "Start command lines to read limits" is on in Settings > General, off by default. Then it starts your `claude`, found in the path of adapters, with `--print --verbose --input-format stream-json --output-format stream-json --no-session-persistence --tools "" --strict-mcp-config --settings '{"disableAllHooks":true}'`, without `CLAUDE_CODE_ENTRYPOINT`, `CLAUDECODE`, `CLAUDE_CODE_SSE_PORT` and `CLAUDE_PROJECT_DIR`, and sends it the control requests `initialize` and `get_usage`. That `claude` asks Anthropic with your account. `get_usage` is undocumented and its authors say its answer may change, so this may stop working in any release of Claude Code. The process ends 90 seconds after the last reading. It was built and tested against a script that answers like the program read by the study, never against a real `claude`: see [the study](../../documentation/roadmap/limits.md) and [the checks](../../documentation/roadmap/checks.md#32-plan-limits).

## Checks by hand

The adapter was tested against headless runs of Claude Code. These need an interactive session and are not tried by hand. Each one is a few steps; write down what the line in italics asks.

Prepare once. Run Blossom with the adapter, then, in another terminal:

```sh
cd "$(mktemp -d)"
claude --settings "<absolute path of the clone>/adapters/claude/settings.json" --permission-mode default --model haiku
```

Accept the trust dialog. The notch shows nothing yet: the tile appears with the first prompt. In each check, "ask" means type the prompt.

1. **Who shows the request.** Ask `run the bash command touch probe.txt`. *Does the request panel open at the same moment as the dialog in the terminal, or does the terminal show no dialog and wait?*
2. **Allow.** Answer Allow in Blossom. *Does `probe.txt` exist, and did the dialog in the terminal close by itself?*
3. **Reject.** Ask `run the bash command touch rejected.txt` and answer Reject in Blossom. *Is there no `rejected.txt`, and does Claude Code say it was rejected in Blossom?*
4. **Always.** Ask `run the bash command node -e 'console.log("same")'` and answer Always, when the panel offers it. Ask the same again. *Does the second one run without asking, and is there no `.claude/settings.local.json` in the folder?*
5. **Answering in the terminal.** Ask `run the bash command sleep 30` and allow it in the terminal. *Does the request leave the panel at once, or only when the command ends half a minute later?*
6. **Denying in the terminal.** Ask `run the bash command touch denied.txt` and deny it in the terminal with `esc`. *Does the request stay in the panel, and for how long?* While it is there, and within the minute, answer Allow in Blossom. *Does anything run, and is there a `denied.txt`?* Nothing must run.
7. **Answering nowhere.** Ask `run the bash command touch late.txt` and wait more than a minute. *Does the request leave the panel after a minute, and does the dialog in the terminal still take an answer?*
8. **A slow command.** Ask `run the bash command sleep 30`, wait ten seconds and answer Allow in Blossom. *Does the amber badge leave at once, or only when the command ends?*
9. **Quitting Blossom.** Quit Blossom and ask `run the bash command touch alone.txt`. *Does Claude Code keep working and show its own dialog, with no hook error in the terminal?*
10. **A failed turn.** With Blossom running, start another session with the same command and `--model nonexistent-model-xyz` in place of `--model haiku`, and ask `hi`. It costs nothing: the model does not exist. *Does the tile show the failed badge?* A headless run reported the failure, with a copy of the hooks that did not skip headless runs.
11. **The desktop app and the IDE extension.** Neither takes `--settings`, so the hooks go in the settings of a temporary project folder, never in your own settings: run `mkdir -p <folder>/.claude && cp "<absolute path of the clone>/adapters/claude/settings.json" <folder>/.claude/settings.json` with a new, empty folder. Open that folder in the desktop app, or in the editor with the extension, trust it if it asks, and ask `hi`. *Does the session show up in the notch?* If it does not, run the `entrypoint.log` check in [../../documentation/roadmap/adapter.md](../../documentation/roadmap/adapter.md) to see what that app reports: only `sdk-cli` is taken for a headless run. Delete the folder afterwards.
12. **A Claude Code that is killed.** Start a second session the same way in another terminal, and ask `hi` in both, so both tiles show. In a third terminal, `ps -ax -o pid,tty,command | grep '[c]laude'` lists the Claude Code processes with their terminals; run `kill -9` with the process identifier of the second session. *Does its tile leave within about five seconds?* Leave the first session idle for a minute. *Does its tile stay the whole minute?* It must: a tile that leaves and comes back with the next prompt means the hooks name a process that is not Claude Code.
13. **Two identical calls.** Ask `run the bash command touch twin.txt twice, as two tool calls in one message`. *Does the panel show two requests with the same command?* If it does, answer Allow on the first. *Does the second stay in the panel until you answer it?* The first one running must not take the second out of the panel while Claude Code still waits for it.
14. **Subagents.** Ask `launch two general-purpose subagents in parallel with the Agent tool; each replies with the word ok and uses no tool`. Rest the pointer on the ear while they run. *Does the row of the session say "2 subagents", then "1 subagent", and nothing once both ended?* Then ask for one subagent that runs `sleep 60` in the background and press `esc` while it runs. *Does the chip leave when the turn ends?* Open the detail of the session. *Does it show the folder as a chip and one step per tool, `Agent` among them, with their times?*
15. **A question.** Ask `use the AskUserQuestion tool to ask me which database to use, with the options Postgres, SQLite and Neither`. *Does the request panel open on the question, with the three options and the keycaps 1, 2 and 3, while the terminal shows the same question?* Rest the pointer on the panel for half a second and press `2`. *Does the terminal say that the question was answered with SQLite, and does the agent go on with it?* Ask the same again and answer `1` in the terminal. *Does the question leave the panel?*
16. **Interrupting.** Ask `count from 1 to 300, one number per line` and press `esc` halfway. *Does the tile show done within about ten seconds, without typing anything?* Ask `run the bash command ping -c 60 127.0.0.1`, allow it, and press `esc` in the terminal while it runs. *Is the session done within about ten seconds, with the step `Bash` failed in its detail?* Ask the same again and answer nothing in the dialog for ten seconds, then press `esc` there. *Does the request leave the panel and the session show done?*
17. **The name.** In a clone of a repository, start a session the same way and ask `Explain the reducer` as the first prompt. *Does peek read the repository, the prompt and the branch, and does a second session in the same clone stack with it under `<repository> · 2 sessions`?* Then `/clear` and ask `/compact` first: *does the session stay titled with the branch until a prompt with words?*
18. **A worktree and a branch that changes.** Make a worktree with `git worktree add ../probe -b probe/start` and start a session in it. *Does it stack with the sessions of the clone, titled with its prompt and showing `probe/start`?* Ask `run the bash command git switch -c probe/renamed`, then ask `hi`. *Does the branch beside the title become `probe/renamed` within a few seconds, with the title unchanged?* If the clone is in Documents or Desktop, write down whether macOS asked whether Blossom may reach that folder. Remove the worktree after.
19. **Another agent.** This one needs Devin CLI or Grok Build, signed in, and Blossom running with the adapter; it needs no Claude Code. In a new, empty folder run `mkdir -p .claude && cp "<absolute path of the clone>/adapters/claude/settings.json" .claude/settings.json`, and add one hook that only logs what the guard reads: `jq '.hooks.PreToolUse[0].hooks += [{type: "command", command: "env | grep -E \"^(GROK_HOOK_EVENT|DEVIN_PROJECT_DIR|TRAE_PROJECT_DIR)=\" >> env.log; cat > /dev/null"}]' .claude/settings.json > settings.json && mv settings.json .claude/settings.json`. Start `devin` there, or `grok` and trust the folder, and check with `/hooks` where the agent supports it that the hooks of `.claude/settings.json` are loaded. Ask `run the bash command touch other.txt`. *Does no tile show in the notch and no request open in Blossom, and does the agent ask in its own terminal at once, with no hook error?* *Does `env.log` name `DEVIN_PROJECT_DIR` or `GROK_HOOK_EVENT` with a value?* If a tile shows, or the log is empty, the guard does not hold for that agent: write down the version. Delete the folder afterwards.
20. **A plan.** Start a session with `claude --permission-mode plan` and ask `plan how to add a line to README.md`. *Does the request panel open on "Leave plan mode and start on this plan" while the terminal shows its own dialog?* Answer Approve in Blossom. *Does Claude Code leave plan mode, and in which mode does it go on?* Ask for another plan and answer Keep planning. *Does Claude Code stay in plan mode, and does the model read "Keep planning: the plan was not approved in Blossom."?*
21. **Two questions.** Ask `use the AskUserQuestion tool to ask me two questions at once: which database, Postgres or SQLite, and which cache, Redis or none`. *Does one request in the panel hold both, while the terminal asks them too?* Answer in the terminal: *does the request leave the panel?*
22. **The terminal of a session.** Send a prompt from Terminal, one from iTerm and one inside tmux. *Does each prompt start as quickly as before, within about 50 ms, and does no hook error show in the terminal?*
