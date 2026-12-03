# Phase 47: DeepSeek Harness adapter

## Goal

DeepSeek Harness, the agent harness whose program is `dsh`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its first prompt as its name, its tool calls as steps, and when it waits for an approval.

**State: researched, not built.** Neither way into it is clean enough today: both need a row in a file of the user that every profile of `dsh` reads and that fails the start of every profile when it is wrong, and one of them is an experimental package. What was found, and what would make an adapter honest, is below.

## How it was researched

DeepSeek Harness was not installed or run, and nothing under `~/.dsh` was read. Its documentation and its source, open under MIT, were read at commit `841f76d3c51966375ebed9b25512ebce4ac02079` of [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness), 28 November 2026, its version `0.2.3-alpha.3`: `README.md`, `apps/cli/README.md`, `apps/cli/reference/README.md`, `apps/cli/src/args.ts` and `profile-boot.ts`, `packages/boot/app-boot/README.md` and `src/profile-context.ts`, `profile.ts`, `index.ts` and `compatibility-preflight.ts`, `packages/util/home-paths/src/index.ts`, `vendor/include/src/patch.ts`, `packages/core/session`, `packages/core/agent`, `packages/core/tools`, `packages/interaction/user-approval`, and `packages/experimental/README.md` and `hooks-claude-code`. A statement marked *documented* is in those pages; *in the source* is read in the code at that commit; *supposed* is an inference.

## What DeepSeek Harness is

- An agent built of plugins of Cordis, in "developer preview": "THERE WILL BE COMPATIBILITY-BREAKING CHANGES" (*documented*: `README.md`). It runs on Node 24 or later, and its desktop app on Electron run as Node (*in the source*: `engines`, `apps/desktop-host`).
- Its home is `$DSH_HOME`, or `~/.dsh` (*in the source*: `home-paths`).
- **Profiles.** A profile is `~/.dsh/profiles/<name>`, with a `package.json` that lists its bundles and a `cordis.patch.yml` of its own. One is chosen only on the command line, `dsh <name>` or `dsh --profile <name>`; there is no default profile, no file that names the current one and no variable (*in the source*: `args.ts`, "--profile <name> is required"). The shipped ones, `web`, `acp`, `headless`, `sdk` and `sdk-minimal`, are made from templates on first use, and `desktop` is the app's.
- **Plugins.** A plugin is loaded by a row of a patch, `insert` with the `name` of a package or the path of a file; no folder is scanned for plugins (*in the source*: `app-boot/src/index.ts`, `patch.ts`). There is no step of trust, only a check of compatibility.

## The one place every profile reads

The profiles of `dsh` are composed from the patches of their bundles, then the patch of the profile, then `$DSH_HOME/cordis.patch.yml`, "machine-local preferences shared by every profile, so it outranks the per-profile layer", then the overlays of `--patch` (*documented*: `apps/cli/reference/README.md`; *in the source*: `readProfilePatches`). It is read by the command line, the desktop app and the SDK alike, and watched while `dsh` runs. So connecting `dsh` for every profile, without reading the profiles, means writing one row there. That file:

- is the user's, where `dsh` documents that the user keeps their own preferences;
- is a YAML list at its root, a patch list of rows;
- fails the start of every profile when it does not parse, and when it is empty or holds only comments: "an empty or comments-only file fails boot — disable the layer with `[]` instead" (*documented*: `packages/boot/app-boot/README.md`).

[../decisions/connecting.md](../decisions/connecting.md) writes YAML only as a mapping of mappings whose leaves are lists of entries, and refuses a root that is not a mapping; Disconnect gives a file back empty when only Blossom's entries were in it, which here would stop `dsh` from starting. The module of [../decisions/module.md](../decisions/module.md) is one file of Blossom's own in a folder the agent scans; here it would be two writes, the file and a row that names it, one of them in a file of the user whose mistakes cost every profile.

## The two ways in

| Way | What it is | What it would see | Why not now |
|---|---|---|---|
| A plugin of Blossom's own | A file of JavaScript, `apply(ctx)`, named by a row `insert` of `~/.dsh/cordis.patch.yml` | Through `session/event`, whose listeners are contained: `turn/start`, `turn/end`, the `user/message` of the user, `tool/call` with its name, its identifier and arguments that hold `file_path`, `tool/result`, and `approval/asked` and `approval/decided`, which make the session need you; `session/created` and `session/disposed`, with the folder of the session (*in the source*: `packages/core/session/src/types.ts`, `index.ts`, `user-approval`) | The row in the file of the user, above. Also: a listener of `session/created` that throws vetoes the session, and an error that escapes ends `dsh` (*in the source*: `installFailLoud`), so the module would need the care of the others and more; and the API is a developer preview |
| The bridge of hooks of Claude Code, `@deepseek-ai/dsh-hooks-claude-code` | A package of the installation that runs command hooks of the format of Claude Code from one file, named by `configPath` in a row of the same patch | `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Stop`, `SubagentStart`, `SubagentStop`, with `session_id`, `cwd`, `prompt`, `tool_name`, `tool_input` and `tool_use_id`; no `SessionEnd`, no `PermissionRequest`, no `Notification` (*documented*: its README, "Known Limitations") | It is experimental, "not a product-support commitment" that "may be withdrawn" (*documented*: `packages/experimental/README.md`); it still needs the row in the file of the user, and a file of hooks beside it; it awaits each `PreToolUse`, `PostToolUse` and `Stop` hook, run with `bash -c` in the sandbox of `dsh`, on every call; it reads its file once at load; and it sees no approval and no end of a session |

With the bridge, `dsh` would be an agent of the format of Claude Code for the SDK, with a `HookDialect` of its own like `adapters/devin`, observing; with the plugin, an agent of a module. Either way the turn has a start and an end, so the events are enough. What is missing is the place to install it.

## What would make it honest

One of these:

1. **A folder `dsh` scans.** A folder under `~/.dsh` from which every profile loads the plugins it finds, as Pi loads `~/.pi/agent/extensions`. Then the module of Blossom would be one file there, and the mechanism of the module would take it as it is, with its rules for Node: one import, `node:http`, everything inside `try`, nothing that rejects.
2. **A decision to write a row in a patch list.** A format of [../decisions/connecting.md](../decisions/connecting.md) for a YAML file whose root is a list, that adds one row of Blossom's, `id: blossom`, after the user's and takes it out again, and never leaves the file empty or with comments alone, writing `[]` instead, which `dsh` documents as the empty layer. Plus the module file in a folder of Blossom's own, so connecting writes two things and Disconnect takes out both. It changes the decision of the module, which today installs one file, and touches a file whose mistakes cost every profile; it is for the maintainer to decide.
3. **A stable bridge of hooks**, documented and out of the experimental group, read from a file of the user that `dsh` itself names, as the other agents of the format of Claude Code do. It would still observe only: it has no event of an approval.

And for any of them, an API out of its developer preview.

## Not verified

Nothing was built, so nothing was checked against a real `dsh`.
