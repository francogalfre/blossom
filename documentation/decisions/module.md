# An agent without hooks of the shell is connected by one module of Blossom's own, which only reports

**Status:** accepted. Provisional, for the maintainer to confirm: see "A module inside an agent" in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Context

Every agent Blossom connected until now reports through hooks of the shell, entries of a file of the agent that run `curl` towards the socket of the adapter, or, for OpenCode, through its background service, see [connecting.md](connecting.md) and [socket.md](socket.md). Pi and its fork Oh My Pi have neither: they are extended by modules in TypeScript that they load into their own process, from a folder of extensions, and that receive their events. Pi runs on Node 22 or later, or as a binary built with Bun; Oh My Pi runs on Bun only. Gajae-Code, a fork of Oh My Pi, loads the same modules from its folder of extensions, on Bun. MiMoCode, a fork of OpenCode 1, loads plugins in TypeScript from its folder of plugins into its process, on Bun. Amp, which is closed, runs plugins in TypeScript from its folder of plugins with Bun, each in a process of its own that Amp starts and ends, and sends them its events.

Code that runs inside the process of another program can do everything that program can: read every file the agent reads, see every prompt and every answer, call every tool, change what the agent does. A hook is a separate process that receives one payload and ends; a module stays for the whole session, and its errors and its waits are the agent's. Installing one is a step further than writing a hook.

## Decision

### What Blossom installs, and where

One file per agent, of Blossom's own, named `blossom.ts`, in the global folder of extensions or of plugins of the agent: `~/.pi/agent/extensions/blossom.ts` for Pi, `~/.omp/agent/extensions/blossom.ts` for Oh My Pi, `~/.gjc/agent/extensions/blossom.ts` for Gajae-Code, `~/.config/amp/plugins/blossom.ts` for Amp and `~/.config/mimocode/plugins/blossom.ts` for MiMoCode. Each agent loads every `.ts` file of that folder when it starts a session or itself, without a step of trust, and none merges it with a file of the user. The file is the template of the package, `extension.ts` of `adapters/pi`, `adapters/omp` and `adapters/gjc`, or `plugin.ts` of `adapters/amp` and `adapters/mimo` in this repository, written byte for byte. `PI_CODING_AGENT_DIR`, `PI_CONFIG_DIR`, the profiles of Oh My Pi, `GJC_CODING_AGENT_DIR`, `GJC_CONFIG_DIR`, `XDG_CONFIG_HOME` and `MIMOCODE_HOME` are not followed, as `CODEX_HOME` is not.

It fits the model of [connecting.md](connecting.md) with one more format, chosen by the extension of the target as the others are: `.ts` is a **module**, and its template is the whole file.

- **Blossom's.** The file is Blossom's when it names the socket of its adapter, `Library/Application Support/Blossom/pi/socket`, or `…/omp/socket`, `…/gjc/socket`, `…/amp/socket` and `…/mimo/socket`, the way a hook is Blossom's when its command names it. Another file at that path is the user's: Blossom does not write it, does not delete it, and its row says the file has a shape Blossom does not know.
- **Connect** writes the template when the file is missing or blank, with the mode `0600` and the folders it creates `0700`. When the file is the template already, nothing is written.
- **Inspect** says `Complete` when the file is the template byte for byte, `Outdated` when it is Blossom's and differs, `Absent` when it is missing or blank.
- **A file that changed.** A module of an earlier version of Blossom and a module the user edited are both Blossom's and both differ: the row says "Its hooks are not the ones this Blossom installs" and offers Repair, as for a hook the user changed. Nothing is written until the user presses it. Repair keeps a dated copy of the file first, in `~/Library/Application Support/Blossom/backups/<agent>/<stamp>.ts`, and then writes the template with the atomic write of the hooks.
- **Disconnect and `--uninstall`** delete the file when it is Blossom's, after the same copy, and only when its bytes are still those read. They touch nothing else of the folder: the other modules of the user stay. A link at that path is removed, not the file it leads to. A file that is not Blossom's stays.
- **An update.** A Blossom with another template finds the installed module `Outdated`, as it finds hooks, and Repair writes the new one.
- **The package.** The packager of the SDK and the manifest of a package accept a template ending in `.ts`, which they refused; the template still goes in `hooks/` of the package, under the digest of its manifest. A Blossom that does not know `.ts` refuses such a package from the catalog and runs the one it includes.

### What the module does, and what it does not

The module registers handlers for the events it reports and for nothing else, and each handler does only this: it reads the identifier of the session and the folder from the context the agent gives, picks a few fields of the event, and puts one line of JSON in a queue. The queue posts each line with `node:http` to the socket of the adapter, the same Unix socket of the user that the hooks post to, one after the other, so the adapter reads them in the order they happened, each with the process of the agent in the header `Blossom-Process`.

- **It never blocks the agent.** Every handler returns at once, with nothing, never a promise: the agents wait for the promise a handler returns. Amp is the one exception to "nothing": its `agent.start` and `agent.end` are requests whose answer it waits for, so the plugin answers them at once with the answers that change nothing, `{}` and nothing, the ones its documentation shows, and posts after. A post waits one second at most, a plan review sixteen minutes at most, and then gives up. The queue holds 256 lines at most and drops the oldest. Each post opens its own connection: a connection kept open across posts stalled the queue in Bun once the adapter started again, and a test holds it.
- **It swallows every error.** Every handler, every callback and every timer runs inside `try`, and an error of the connection is ignored: with Blossom closed, the agent notices nothing. A raw callback that throws would end the session of Oh My Pi, and a hook `event` that throws in MiMoCode would throw inside the loop that hands every plugin its events; a hook of MiMoCode takes its arguments apart inside `try` too.
- **It reads no file, reaches no network, starts no program and logs nothing.** It imports `node:http` and nothing else, which Node and Bun bring; no package of the agent, not even its types, which the module writes for itself.
- **It changes nothing.** It never listens to `tool_call` or `tool_result`, whose handlers can block or rewrite a call, and a `tool_call` handler that throws blocks the tool in Pi, Oh My Pi and Gajae-Code. In Amp it never listens to `tool.call`, whose handler must say whether the tool runs, or to `tool.result`, which Amp awaits before the model sees a result: no step of Amp is shown for that reason, see [../roadmap/amp.md](../roadmap/amp.md). In MiMoCode it returns only `event`, which is never awaited, and `chat.message`, and never `tool.execute.before`, `permission.ask` or a hook of the requests to the model; it never uses the client MiMoCode hands a plugin. Its handlers return nothing that changes an event. The one thing it answers is a plan review of Oh My Pi, with `ctx.resolvePlanReview`, and only with what the user picked in the notch.
- **In what it runs.** The agents load the file as TypeScript without compiling it: Pi with `jiti`, Oh My Pi, Gajae-Code, Amp and MiMoCode with the transpiler of Bun. The module uses only syntax all take, and types of its own.

Each agent gets a file of its own, because the installed module must stand alone, without an import of Blossom, and name its own socket; the events also differ, see each roadmap. A module maps the events of its agent to the few the SDK reads, so the side of the adapter, reading what a module posts and following its sessions, lives once, in the SDK, `sdks/adapter/source/extension`, for the five.

### What it sends

The module runs where everything is: the prompts, the arguments and the output of every tool, the whole conversation. It sends only a list of fields, so the socket never carries what a tool printed, a command, the content of a file or an answer of the model:

| Event | Sent |
|---|---|
| Every event | Its name, the identifier of the session, the folder of the session, the process of the agent |
| `input` | The first 4096 characters of the prompt, the most the title reads; the values of the 14 variables a terminal sets that [place.md](place.md) names, and the process of the agent and its parent |
| `tool_execution_start` | The identifier of the call, the name of the tool, and `path` of its arguments when it is a text |
| `tool_execution_end` | The identifier of the call, the name of the tool, whether it failed |
| `tool_approval_requested`, `tool_approval_resolved` | The identifier of the call and the name of the tool |
| `agent_end` | Whether the agent continues by itself |
| `session_shutdown` | Its reason, for Pi |
| `plan_review_requested` | The identifier of the review and the text of the plan |
| `plan_review_resolved` | The identifier of the review |

These are the names the SDK reads. The modules of Gajae-Code, Amp and MiMoCode map the events of their agent to them, and send nothing more: Gajae-Code sends its `agent_failed` as `agent_end`; Amp sends `agent.start` as `input` and `agent.end` as `agent_end`, with the identifier of the thread as the session and the root of its workspace as the folder; MiMoCode sends the first text a user typed in a message as `input`, `session.status` busy and idle as `agent_start` and `agent_end`, a tool part as a step, `permission.asked` and `question.asked` with their answer as an approval, with the kind of the permission as the name of the tool, never its patterns, and `session.deleted` as `session_shutdown`.

The filter is in the module, not in the adapter: sending less keeps the rest off the socket, where a process of the user that listened in Blossom's place would read it. The adapter keeps less again, as every adapter: the title, from the first line of the first prompt; the label of a step, the name of a tool, or the verb and the name of a file without its folder; the folder, to read the repository and the branch; the terminal; and, while a review waits, the plan, shown only in its panel, see [content.md](content.md).

### The terminal

The module runs in the process of the agent, which holds the terminal and its environment; the plugin of Amp runs in a process Amp starts for it, whose environment and terminal are supposed to be those of `amp`. With each prompt it sends the variables [place.md](place.md) names, as the hook of a prompt does, and the processes of the agent and of its parent. The adapter reads the terminal device of the agent with `/bin/ps -o tty= -p <process>`, with no shell and an empty environment, and gives both to `terminalOfEnvironment` of the SDK, which checks every value with the same rules as `terminalOf` checks the headers of a hook.

### Threats and the test of each

| Threat | What holds it | Test |
|---|---|---|
| Blossom is closed, or the adapter does not answer, and the agent waits or fails | Handlers return at once with nothing; posts give up; errors are swallowed | "without blossom, pi notices nothing" and "an adapter that never answers costs pi nothing" in `adapters/pi/tests/module.ts`; "without blossom, oh my pi notices nothing" in `adapters/omp/tests/module.ts`, and the same test in `adapters/gjc`, `adapters/amp` and `adapters/mimo` |
| The context of a runtime that was replaced throws when it is read | The read is inside `try` | The same tests, with a context that throws |
| The module changes what the agent does | No `tool_call`, no `tool_result`, nothing returned; a review answered only with the choice of the user; in Amp no `tool.call`, no `tool.result`, and `{}` and nothing answered; in MiMoCode two hooks, `event` and `chat.message` | "the module listens to the events it reports …" in each, which lists every event it listens to; "the plugin listens to the start and the end of a turn alone …" in `adapters/amp`, which also checks what it answers; "the plugin hooks the events and the prompt alone …" in `adapters/mimo` |
| The module reads files, reaches the network, starts programs or logs | One import, `node:http`, and none of those calls | "the module is one file that imports node:http alone …" in each |
| A prompt, a command, a content or the output of a tool reaches the socket | A list of fields per event | "the module sends a few fields of each event and never what a tool printed or ran" |
| Events arrive out of order and a step ends before it starts | One queue, one post at a time | "a turn of pi reaches the notch through its module, in order", and the turn of each other agent |
| A stale connection stops every post after Blossom restarts | A connection per post | "an adapter that restarts gets the posts that follow" |
| A hostile variable of the environment forges a terminal | The checks of `terminalOf`, now shared | "the terminal a module sends passes the checks of a hook …" in `sdks/adapter/tests/extension.ts` |
| Blossom overwrites or deletes a module of the user | Only a file that names the socket is Blossom's | `a_module_of_the_user_where_blossom_puts_its_own_is_left_as_it_is` in `crates/infrastructure/src/connection/tests.rs` |
| An edited or older module is replaced without a word | `Outdated`, and only Repair writes, after a dated copy | `every_agent_of_a_module_gets_one_of_blossom_that_repair_replaces_and_disconnect_deletes` |
| Disconnect or the uninstaller leaves the module, or takes a module of the user | The file of Blossom's alone is deleted | The same test, and `the_modules_of_blossom_are_deleted_and_those_of_the_user_stay` in `crates/infrastructure/src/uninstallation/tests.rs` |
| A plan is approved without the user | Only the option the user picked, sent back on the request of that review; a review answered in the agent withdraws the panel | "a plan review is approved, or sent back …" and "a plan review answered in oh my pi withdraws the request …" |
| A review answered in the terminal and in the notch is answered twice, or a review left by a Blossom that quit holds a promise or the queue | The module awaits nothing; an answer in the agent drops the post and withdraws the panel; Oh My Pi keeps the first answer; a post that fails answers nothing and leaves the review in the agent | "a plan review answered in oh my pi withdraws the request and answers nothing" and "a plan review left when blossom quits answers nothing, and the posts that follow arrive" |

What no test holds: no agent was installed or run. The module was loaded into doubles of their API of extensions or of plugins, written from their source, or for Amp, which is closed, from its documentation and its published types; that the real agents load it, call its handlers with those fields, and let `node:http` reach a Unix socket from Bun and from Node is supposed. A process that runs as the user can post to the socket and answer a plan review, as it can answer a permission of Claude Code, see [socket.md](socket.md).

## Consequences

- Pi, Oh My Pi, Gajae-Code, Amp and MiMoCode connect with one click, like the agents with hooks, and Disconnect takes out one file.
- The module runs as the agent, in every session, with the rights of the agent; what it does is one file of about two hundred lines, readable in the folder of extensions or of plugins.
- Oh My Pi starts the batches of subagents of `task` only when the call ends, never while it streams, as long as a module listens to `tool_approval_requested`: its documentation, and `hasLifecycleHandlers` in `packages/coding-agent/src/speculation/host.ts`, turn that speculative launch off for any extension with handlers of approvals, `tool_call` or `tool_result`. This is a change of the agent caused by Blossom: the row of Oh My Pi in Settings > Agents says it, and whether to keep it is left to the maintainer in [../roadmap/README.md](../roadmap/README.md#pi-and-oh-my-pi-adapters). Pi, Gajae-Code, Amp and MiMoCode have no such launch, and their modules listen to nothing whose listeners change how they work.
- A session open when Blossom connects reports from its next start, or after `/reload` in Pi and `plugins: reload` in Amp.
- Amp shows no steps and no tool in use: the only events of its tools are requests that the plugin would have to answer for every call. A session of Amp never needs you, and leaves when the process of the plugin ends.
- A user who edits the module sees it as outdated, and Repair puts the template back, keeping the edit in the backups.
- Rejected: one module for several agents, which would need to tell them apart at run time to name its socket. Rejected: a module that imports the SDK, which would need a package installed beside it. Rejected: filtering in the adapter only, which leaves the whole event on the socket. Rejected: an empty file on Disconnect, which the agents would load and report as a module without a factory. Rejected: a module of DeepSeek Harness, which loads plugins only from a row of a patch list of the user that every profile reads, so connecting it would write two files, one of them the user's; see [../roadmap/dsh.md](../roadmap/dsh.md).
