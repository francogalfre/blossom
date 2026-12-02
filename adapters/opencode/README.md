# OpenCode adapter

Shows the sessions of OpenCode 2 in the notch: working, done at the end of a turn, failed when a turn fails, what the tool in use does, its repository and its branch, its tool calls as steps and how many subagents run. Its permission requests are answered from Blossom, with Allow or Reject, and so are its questions of one choice.
OpenCode 2 runs one background service per user, which the terminal, the desktop app and `opencode run` all connect to. The adapter connects to it as one more client: it reads the file where the service registers itself, subscribes to its events, and replies to a permission or a question the way OpenCode's own clients do. **Nothing is installed in OpenCode and nothing of its configuration changes.**

You need:

- Blossom. It includes this adapter and the Bun that runs it; from a clone, `bun run build` makes one.
- OpenCode 2, which runs the background service. Read from the source of `v2.4.3`, and not yet run against a real OpenCode. OpenCode 1 has no such service unless it is started with `--port`, and the adapter does not connect to it.

How it is built, what was read and what is not verified is in [../../documentation/roadmap/opencode.md](../../documentation/roadmap/opencode.md).

## Connect from Blossom

The quickest way. Blossom finds OpenCode on your Mac, and connecting it is one click: "Continue" on the second step of the introduction, with OpenCode checked, or its switch in Settings > Agents. Blossom adds this adapter to its configuration and starts it. It writes nothing outside its own configuration: there is no hook to install. "Disconnect", shown while the agent is off, takes the adapter out. See [the decision](../../documentation/decisions/connecting.md).

## Run Blossom with the adapter

From the root of the clone:

```sh
bun install && bun run bootstrap && bun run build
BLOSSOM_CONFIGURATION=adapters/opencode/configuration.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

`bootstrap` installs the toolchain the build needs; see [../../documentation/contributing.md](../../documentation/contributing.md).

The notch shows nothing until a session of OpenCode works. Then use OpenCode as usual, in any folder.

### From Finder

An app opened from Finder reads `~/Library/Application Support/Blossom/configuration.json`. Name the adapter by its package, which Blossom includes, so neither a path nor Bun is needed:

```json
{ "adapters": [{ "package": "opencode" }] }
```

If the file already exists, add the adapter to its `adapters` list instead. Then open `apps/macos/build/Build/Products/Debug/Blossom.app`. The adapter runs from inside the app, so moving or updating the app changes nothing in the file; how Blossom finds a package is in [`../../documentation/architecture/adapters.md`](../../documentation/architecture/adapters.md).

An app opened from Finder does not get the variables of your shell. If you set `XDG_STATE_HOME`, the adapter started from Finder looks in `~/.local/state` and does not find the service; start Blossom from a terminal then.

## Remove

Turn the adapter off in the Agents pane of settings, then Disconnect it; one added by hand is removed there. There is nothing to undo in OpenCode.

## What to know

- **Permissions are answered from Blossom, or in OpenCode.** A request of OpenCode opens the request panel with Allow and Reject; OpenCode asks in its own interface at the same time, and the first answer wins. An answer in OpenCode withdraws the panel. Allow replies "once": Blossom does not offer "always", which saves rules the panel does not show. The title of the request is its kind and what it is about, such as `shell git push origin main`.
- **Questions of one choice are answered from Blossom.** When OpenCode asks one question with one to four options to pick one from, Blossom asks it, and your pick is OpenCode's answer. Several questions, a choice of several options, more than four options, options whose names Blossom cannot tell apart, such as two that differ only by a space, and any other form stay in OpenCode, and the session needs you until you answer there. A custom answer can only be typed in OpenCode.
- **Subagents are part of their session.** A subagent of OpenCode is a session of its own whose parent is the session that started it. The adapter never shows it as a session: it counts the subagents that work in the session you started, and raises their requests in it.
- **The name is the repository and the branch.** OpenCode titles a session from your first prompt; Blossom does not show that title, which a model writes. The events it reads carry no prompt, so a session is named after the repository and the branch of its folder, read from `HEAD` and the pointers of `.git` at most once every five seconds, without running `git`: `blossom · plugin/clocks`, and the sessions of one repository stack. Outside a repository the name of the folder is the title. A step says what its tool does, from its name, such as `Running a command` or `Editing a file`. See [../../documentation/decisions/names.md](../../documentation/decisions/names.md).
- **A session shows up when it works.** A session that was already working when the adapter connected shows at once, from the list of active sessions of the service.
- **A reply OpenCode refuses leaves the session needing you.** If the service refuses or does not answer the reply to a permission or a question, the session turns amber and you answer in OpenCode.
- **A service that goes silent is left.** The service sends a heartbeat every fifteen seconds; after forty-five seconds without a byte the adapter connects again.
- **Sessions leave when the service stops.** When the stream of the service ends, because OpenCode stopped its service or restarted it, every session leaves the notch and pending requests are withdrawn: the events in between are lost. They come back with their next event. A session you delete in OpenCode leaves at once; a session you only stop using stays, done, until you dismiss it.
- **The service is reached on the loopback only.** The adapter reads `$XDG_STATE_HOME/opencode/service.json`, or `~/.local/state/opencode/service.json`, which OpenCode writes with the mode `0600`. It reads the file only when it is a regular file of yours that nobody else can read or write, not a link or a pipe, of 64 KiB at most. It connects only to an `http:` address on `127.0.0.1`, `localhost` or `[::1]` with nothing but a port after the host, only while the process the file names exists and is yours, and it never follows a redirect. So a file left behind by a service that crashed is not used, and the password it holds is not sent to whatever took the port since. A program of yours that took both the port and the identifier of the process would still get it. If you configured the service to listen on another host, the adapter does not connect.
- **The adapter holds the password of the service.** That password lets a client do anything OpenCode can: prompt a session, run a command. The adapter subscribes to events, reads a session, and replies to permissions and forms, and nothing else; it never writes the password anywhere, and never logs it. Any program running as you can read the same file.
- **Nothing is stored and nothing leaves the Mac.** The adapter keeps in memory which session is the parent of which, the folder of each, the identifiers of pending requests and the names of running tools. The output of a tool and the metadata of a permission arrive inside the events it subscribes to and are dropped unread; it reads no prompt and no answer of the model, and it writes nothing to disk.
- **Sixty-four sessions and sixteen requests at most.** Blossom stops an adapter that lists more than 128 sessions or holds more than 32 requests. So when a sixty-fifth session works, the adapter closes the one it heard from least recently, and past sixteen pending requests a new one makes its session need you, and you answer in OpenCode.
- **A Blossom that is not running costs OpenCode nothing.** The adapter is a client; OpenCode does not wait for it. With no service running, the adapter looks for the file every two seconds.

## Checks by hand

The adapter was tested against a server that speaks what the source of OpenCode 2.4.3 says, never against OpenCode: OpenCode needs a provider to work. Each check below needs OpenCode 2 and a provider. Write down what the line in italics asks.

Prepare once: run Blossom with the adapter, then, in another terminal, `cd "$(mktemp -d)"` and `opencode`.

1. **The registration.** `ls -l "${XDG_STATE_HOME:-$HOME/.local/state}/opencode/service.json"`. *Is it there, of mode `-rw-------`, while OpenCode runs?*
2. **A turn.** Ask `hi`. *Does the tile appear, named after the repository and the branch, or the folder outside a repository, with no badge, and turn green when the answer ends?* That is `session.execution.started` and `session.execution.succeeded`.
3. **A tool.** Ask `list the files of this folder`. *Does live show the tool, and detail list it as a step?*
4. **A permission answered in Blossom.** Ask `run the shell command touch probe.txt` with a configuration that asks before running commands. *Does the request panel show `shell touch probe.txt`?* Allow it in Blossom. *Does OpenCode withdraw its own prompt and run the command?*
5. **A permission answered in OpenCode.** Ask again and answer in OpenCode. *Does the panel leave the notch?*
6. **A rejection.** Ask again and reject it in Blossom. *Does OpenCode report the command rejected?*
7. **A question.** Ask `ask me to pick between two options, one question, before you answer`. *Does Blossom show the question with its options, and does your pick reach OpenCode?*
8. **Several questions.** Ask `ask me two questions at once before you answer`. *Does the badge turn amber, with no panel, and leave once you answer in OpenCode?*
9. **A subagent.** Ask for a task that delegates to a subagent. *Does one tile stay, with the number of running subagents in peek, and no second tile?*
10. **A failure.** Use a model that fails, and ask `hi`. *Does the tile turn red, and stay red after OpenCode goes idle?*
11. **An interrupt.** Ask `count from 1 to 300, one number per line` and interrupt it. *Does the tile turn green?*
12. **The service stops.** Run `opencode service stop`, or quit every OpenCode. *Do the tiles leave the notch? When OpenCode starts again and you ask `hi`, does the tile come back?*
13. **A second client.** With the terminal open, ask something from the desktop app of OpenCode. *Does its session show too?*
