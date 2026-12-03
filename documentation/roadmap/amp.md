# Phase 45: Amp adapter

## Goal

Amp, the coding agent whose program is `amp`, shows up in the notch next to the other agents: its threads as sessions, working while a turn runs and done when it ends, its first prompt as its title, and its folder as its name.

**State: built, from the documentation.** The adapter is in `adapters/amp`, connected with one click like the others, and was never run against a real Amp: nothing below is *tested*. Amp is not open source, so no source was read; everything rests on its documentation and its published types. It uses the mechanism of [../decisions/module.md](../decisions/module.md), with a plugin of Amp for the module, and the piece of the SDK of [pi.md](pi.md) as it is. What a run must show is in "Not verified" and in the checks of [../../adapters/amp/README.md](../../adapters/amp/README.md#checks-by-hand).

## How it was researched

Amp was not installed or run, and nothing under `~/.config/amp` was read. Read on 3 December 2026: [Plugins](https://ampcode.com/docs/customize/plugins), modified 25 November 2026; the [plugin API reference](https://ampcode.com/docs/plugin-api), the generated reference of `@ampcode/plugin`, with no date; [Tools](https://ampcode.com/docs/tools); [Execute mode](https://ampcode.com/docs/cli/execute-mode), [Settings](https://ampcode.com/docs/cli/settings) and [Runners](https://ampcode.com/docs/cli/runners); and the types of `@ampcode/plugin` `0.0.0-20261203001628-g93e7914`, published on npm on 3 December 2026 under the Amp Commercial License, read and not copied. A statement marked *documented* is on those pages or in those types; *supposed* is an inference.

## Plugins of Amp

### Where and how they load

- Amp loads the plugins of `.amp/plugins/` of a project, of `$XDG_CONFIG_HOME/amp/plugins/` or `~/.config/amp/plugins/` on macOS, and the personal and workspace plugins of its settings; a single-file plugin is a `.ts` or `.js` file there (*documented*: Plugins, "Plugin Locations and Precedence"). Blossom writes `~/.config/amp/plugins/blossom.ts` and does not follow `XDG_CONFIG_HOME`.
- No step of trust is documented: "Plugins run code in your environment, so only load plugins you trust" (*documented*). `plugins: reload` loads them again.
- A plugin is "executed using Bun" and is a "long-lived process that may run for multiple threads concurrently"; its process is terminated after its dispose callbacks, about three seconds (*documented*: reference). That this process inherits the environment and the terminal of `amp`, and that `node:http` reaches a Unix socket from it, is *supposed*.
- A plugin exports a default function that takes the `PluginAPI` and registers handlers with `amp.on(event, handler)` (*documented*).
- Plugins do not load where there is no executor, and those of `~/.config/amp/plugins` apply "to your projects on that machine" (*documented*).

### Its events

| Event | Payload | Kind |
|---|---|---|
| `session.start` | `thread.id`; when a thread is first sent a message, or opened or switched to | Fire and forget |
| `agent.start` | `thread.id`, `message`, the prompt of the user, `id` | A request: `{ message? }` adds text to the prompt; `ctx.thread.cancel()` stops the turn |
| `tool.call` | `toolUseID`, `tool`, `input`, `thread.id` | A request: the handler "must return" `allow`, `reject-and-continue`, `modify`, `synthesize` or `error`, which "stops the thread worker" |
| `tool.result` | `toolUseID`, `tool`, `input`, `status`, `error`, `output`, `thread.id` | A request: "fires after a tool finishes and before the result is sent back to the model"; nothing keeps the result |
| `agent.end` | `thread.id`, `message`, `id`, `status` `done`, `error` or `cancelled`, `messages` | A request: `{ action: "continue" }` starts another turn; nothing ends it |
| `changes.prompt` | `thread.id`, `workflow` | A request |

(*documented*: reference, `PluginEventMap` and `PluginRequestResultMap`.) There is no event for the end of a thread, for an approval or for a question; "By default, Amp does not ask for approval before running tools" (*documented*: Plugins, Tools). Neither tool event fires for the tools that run on the servers of Amp, `Task` among them (*documented*).

### Why there are no steps

The decision of the module never listens to an event whose handler can block or change what the agent does. Every event of Amp but `session.start` is such a request, and two of them carry each tool:

- A handler of `tool.call` must answer whether the tool runs, and Amp waits for the answer before it runs it: the examples of the documentation await a confirmation of the user inside it. One answer, `error`, stops the thread.
- What Amp does when a handler of `tool.call` throws, never answers, answers late or answers nothing is not documented, nor whether a timeout bounds it.
- `tool.result` is awaited the same way, before the result reaches the model.

Listening there would put Blossom between Amp and every tool call it runs, with an answer that Blossom would make for every call and failures no one documents. That is not harmless, so the plugin does not listen to either, and Blossom shows a turn of Amp as working with no tool in use and no steps.

### What the plugin listens to

- `agent.start`: it answers `{}`, the answer that adds nothing to the prompt, at once, as the example "Turn Stats" of the documentation does, and then queues the prompt.
- `agent.end`: it answers nothing, which starts no other turn, at once, as the same example does, and then queues the end.

Both are requests whose answers Amp waits for, and both are answered before anything else happens, with the answers that change nothing. This is the one way the plugin of Amp departs from the modules of Pi and Oh My Pi, whose handlers return nothing at all; see [../decisions/module.md](../decisions/module.md).

### What a session is

- **A thread.** `thread.id`, `T-` and an identifier, names a session; the plugin is told of every thread its client runs, side threads included (*documented*). Each is a session of its own.
- **A turn.** `agent.start` starts it and `agent.end` ends it, whatever its status; Blossom shows it done.
- **The title.** `message` of the first `agent.start`, cut to 4096 characters by the plugin.
- **The folder.** `amp.system.workspaceRoot`, "the root of the workspace or repository the user has open", the same for the whole process of the plugin (*documented*); a `file:` address is turned into a path, anything else names no folder.
- **The end.** No event ends a thread. Its session leaves when the process of the plugin ends, which Blossom checks every five seconds, the process the plugin sends with each post; that Amp ends it when it quits is *supposed* from its dispose budget.
- **Needing you.** Never: no event says that Amp waits for the user. The state of a thread, `awaiting-approval`, is an observable a plugin could subscribe to (*documented*), outside the events; it is not used.

## Decisions

- The plugin is `~/.config/amp/plugins/blossom.ts`, a copy of `adapters/amp/plugin.ts`, named `plugin.ts` in the package since it is a plugin of Amp.
- It listens to `agent.start` and `agent.end` alone, answering `{}` and nothing at once; never to `tool.call`, `tool.result` or `changes.prompt`.
- No steps, no tool in use, no session that needs you.
- The tile shows initials on `#f2f2f0`, with black: the `amp` of Simple Icons is the web framework AMP, see [../design/logos.md](../design/logos.md).

## What would add steps

Amp documenting that a handler of `tool.call` that answers nothing, or throws, lets the call run untouched and costs nothing, or an event of a tool that is only an observation, as `session.start` is. Then the plugin would listen to it and send the name of the tool, its identifier and, for the tools of files, the name of the file.

## Not verified

1. That Amp loads the plugin with no step of trust, and that `node:http` reaches the socket from its Bun.
2. That answering `{}` to `agent.start` and nothing to `agent.end` at once changes nothing, as the examples of its documentation suggest.
3. That the process of the plugin ends when Amp quits, and that it holds the terminal of `amp`.
4. That `workspaceRoot` is a `file:` address of the folder `amp` started in.
5. That an `agent.end` follows every `agent.start`, a cancelled turn's included.
