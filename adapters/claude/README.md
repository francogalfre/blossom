# Claude Code adapter

Shows the sessions of Claude Code in the notch and lets you answer its permission requests from Blossom.
Claude Code reports through hooks: each hook posts its event with `curl` to a Unix socket in your own folder, `~/Library/Application Support/Blossom/claude/socket`, where this adapter listens. Blossom launches the adapter.
The hooks are an entry in a Claude Code settings file. You can pass that file to one session, or install its hooks for every session.

You need:

- A built Blossom, from a clone of this repository.
- [Bun](https://bun.sh), which runs the adapter.
- Claude Code. Tested on 2.1.333; hook payloads are not versioned, so a later version may differ.
- `curl`, which every hook runs as `/usr/bin/curl -q`. macOS ships it.
- `jq`, only to install or remove the hooks for every session.

How it is built, and what was tested, is in [../../documentation/roadmap/adapter.md](../../documentation/roadmap/adapter.md).

## Run Blossom with the adapter

From the root of the clone:

```sh
bun install && bun run bootstrap && bun run build
BLOSSOM_CONFIGURATION=adapters/claude/configuration.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

`bootstrap` installs the toolchain the build needs; see [../../documentation/contributing.md](../../documentation/contributing.md).

The notch shows nothing until a session of Claude Code reports. Run one Blossom at a time: the adapter holds the socket, and the adapter of a second Blossom logs `cannot listen for the hooks of claude code` and exits.

### From Finder

An app opened from Finder reads `~/Library/Application Support/Blossom/configuration.json` and gets no shell `PATH`, so that file names both `bun` and the adapter by absolute path. Create it with this content:

```json
{
  "adapters": [
    {
      "command": "<absolute path of bun>",
      "arguments": ["run", "<absolute path of the clone>/adapters/claude/source/main.ts"]
    }
  ]
}
```

`which bun` prints the first path and `pwd`, in the root of the clone, the second. If the file already exists, add the adapter to its `adapters` list instead. Then open `apps/macos/build/Build/Products/Debug/Blossom.app`.

## Try it in one session

Nothing is installed. With Blossom running, start Claude Code in any project with the hooks of the adapter:

```sh
claude --settings "<absolute path of the clone>/adapters/claude/settings.json"
```

The documentation of Claude Code says the hooks of a settings file do not run until the trust dialog of the folder is accepted, so nothing shows before that.

What you should see:

- The Claude Code tile next to the notch once the session does something, usually its first prompt, and not when `claude` opens. After `/clear` the tile is gone until the next prompt.
- No badge while it works. While it is the only session working the notch is wider, and it says the tool in use, such as `Bash`, for as long as that tool runs; between tools it says the folder.
- The green badge when a turn ends.
- A permission request in the request panel when Claude Code asks before using a tool: what it wants to run, with Allow, Reject and, when Claude Code suggests a rule for it, Always. Control characters, line breaks and reordering characters are shown as their escapes, such as `\n`. Blank-looking characters and a literal backslash are not, and a long command can end below what the panel shows.
- The tile gone when the session closes.

## Install for every session

The `hooks` of `adapters/claude/settings.json` go into your `~/.claude/settings.json`, next to the hooks you already have. Blossom never edits that file: the commands below write a new file, and you put its content in place.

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

Install once. Running the commands again adds every hook a second time; remove first.

A session started after that reports to Blossom. The documentation of Claude Code says a session that is already running picks up hooks added to a settings file; that is not verified.

## Remove

Write your settings without the hooks of the adapter to a new file. The command drops the hooks whose command names the socket, and whatever they leave empty. Every other hook stays as it is.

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

The command above removes the hooks as the adapter ships them. With any other count, a hook that names the socket was changed by hand and stayed: take it out yourself.

A session that got the hooks from `--settings` has nothing to remove.

Hooks installed from the earlier version of the adapter, which listened on port `47821`, do not name the socket, and Blossom no longer listens on that port. A process of any user of the Mac that takes the port receives what those hooks post, and it can also answer them: Claude Code reads the JSON response of an HTTP hook, the decision of a `PreToolUse` hook included, which can allow a tool. That is why they must be removed: run the same commands with `def blossom: (.url // .command // "") | contains("127.0.0.1:47821");` as the second line of the first.

## What to know

- **Auto mode shows no request.** In the auto permission mode Claude Code decides by itself and asks nothing, so Blossom has nothing to show. The same holds whenever a rule or the mode already settles a call. Start a session with `--permission-mode default` to see a request.
- **Always is for the session.** It adds the rule Claude Code suggested, for that session only. The panel shows the command, not the rule, and the rule may be a pattern wider than that one command. The option is there only when every rule Claude Code suggests names one tool and says what it allows, with more than wildcards. Nothing is written to any settings file, and the next session asks again.
- **A minute to answer.** A request not answered in Blossom within sixty seconds is withdrawn, and Claude Code then decides by itself. A headless run denies the call. The dialog of the terminal is expected to take over; that is not verified.
- **Answering in the terminal.** Claude Code may not tell the adapter that you answered there. The request leaves the panel when the tool finishes or its batch ends, or after sixty seconds at the latest, when the hook gives up. A request you deny in the terminal may stay in the panel until then.
- **Questions stay in Claude Code.** When Claude Code asks a question or proposes a plan, the session shows that it needs you, and you answer in Claude Code.
- **Without Blossom, Claude Code works as before.** With Blossom closed nothing listens on the socket. Each hook gives up at once, prints nothing and ends without an error, so the session goes on and Claude Code decides every permission by itself. That holds too when a Blossom that was killed left its socket behind.
- **A permission is never allowed by default.** The hook of a permission request prints what the adapter answered and nothing else. With Blossom closed, the adapter gone, no answer within the minute or any other failure, it prints nothing, which Claude Code reads as no decision. The commands name `/usr/bin/curl` and `/usr/bin/true` in full and ignore the curl configuration of the user. They still trust the environment Claude Code was started in: whoever sets that can already run anything in a hook.
- **The hooks ignore your curl configuration.** Every command starts with `/usr/bin/curl -q`, and `-q` keeps `curl` from reading `~/.curlrc`, `~/.config/curlrc` and the files that `CURL_HOME` and `XDG_CONFIG_HOME` point at. Without it a line of such a file, a `write-out` for example, is printed by every hook, also with nothing listening, and Claude Code reads what a hook prints as its decision: a configuration file could allow a tool. Nothing you set there applies to the hooks, which only talk to the socket.
- **A Blossom that does not answer costs time.** When the adapter is alive but does not answer, with Blossom suspended for example, every event waits one second and a permission request sixty, and none ends in a decision. Those are the bounds of the hooks.
- **Every event runs `curl`.** A hook is a short process, and Claude Code waits for it: about 8 milliseconds per event on the Mac it was measured on, and about 27 while that Mac was busy.
- **Every session shows up.** Once installed, every Claude Code session on the Mac reports, runs of `claude -p` included.
- **Headless runs wait for you.** Once installed, a call that `claude -p` would have denied at once shows a request in Blossom, and the run waits for it for up to a minute.
- **The socket is yours alone.** It lives in a folder only your user can open, and the adapter refuses to start when that folder is a symbolic link or belongs to someone else. Another user of the Mac can neither post events nor take the place of the adapter. A process that runs as you still can: it can show a request that no session raised, withdraw a real one or, by listening on the socket while Blossom is closed, read every hook payload and answer a permission request with allow. That is the trust your own Claude Code settings file already has: such a process can also rewrite `~/.claude/settings.json`. See the known gaps in [../../documentation/roadmap/README.md](../../documentation/roadmap/README.md#known-gaps) and the decision in [../../documentation/decisions/socket.md](../../documentation/decisions/socket.md).
- **The hooks find the socket through `$HOME`.** The adapter derives the same path from the home folder of the user. A session started with another `HOME` does not report, and works as without Blossom.

## Checks by hand

The adapter was tested against headless runs of Claude Code. These need an interactive session and are not verified yet. Each one is a few steps; write down what the line in italics asks.

Prepare once. Run Blossom with the adapter, then, in another terminal:

```sh
cd "$(mktemp -d)"
claude --settings "<absolute path of the clone>/adapters/claude/settings.json" --permission-mode default --model haiku
```

Accept the trust dialog. In each check, "ask" means type the prompt.

1. **Who shows the request.** Ask `run the bash command touch probe.txt`. *Does the request panel open at the same moment as the dialog in the terminal, or does the terminal show no dialog and wait?*
2. **Allow.** Answer Allow in Blossom. *Does `probe.txt` exist, and did the dialog in the terminal close by itself?*
3. **Reject.** Ask `run the bash command touch rejected.txt` and answer Reject in Blossom. *Is there no `rejected.txt`, and does Claude Code say it was rejected in Blossom?*
4. **Always.** Ask `run the bash command node -e 'console.log("same")'` and answer Always, when the panel offers it. Ask the same again. *Does the second one run without asking, and is there no `.claude/settings.local.json` in the folder?*
5. **Answering in the terminal.** Ask `run the bash command sleep 30` and allow it in the terminal. *Does the request leave the panel at once, or only when the command ends half a minute later?*
6. **Denying in the terminal.** Ask `run the bash command touch denied.txt` and deny it in the terminal with `esc`. *Does the request stay in the panel, and for how long?* While it is there, and within the minute, answer Allow in Blossom. *Does anything run, and is there a `denied.txt`?* Nothing must run.
7. **Answering nowhere.** Ask `run the bash command touch late.txt` and wait more than a minute. *Does the request leave the panel after a minute, and does the dialog in the terminal still take an answer?*
8. **A slow command.** Ask `run the bash command sleep 30`, wait ten seconds and answer Allow in Blossom. *Does the amber badge leave at once, or only when the command ends?*
9. **Quitting Blossom.** Quit Blossom and ask `run the bash command touch alone.txt`. *Does Claude Code keep working and show its own dialog, with no hook error in the terminal?*
10. **A failed turn.** With Blossom running, start another session with the same command and `--model nonexistent-model-xyz` in place of `--model haiku`, and ask `hi`. It costs nothing: the model does not exist. *Does the tile show the failed badge?* In a headless run the adapter reports the failure.
