# Changelog

What changes in Blossom from one release to the next, written for the people who use it. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

This file is the one source of the release notes: a release takes the text of its section, and the update feed shows the same text. A tag fails before anything is built unless its version has a section `## [1.2.3] - YYYY-MM-DD`, dated no later than the day of the tag, with at least one line and a link `[1.2.3]: ` at the end; write the links of that section as whole addresses, since GitHub and the dialog of an update do not read them from this folder. See [roadmap/distribution.md](roadmap/distribution.md#the-release-workflow). A change that someone using Blossom would notice adds a line under Unreleased in the same pull request; see [contributing.md](contributing.md).

## [Unreleased]

Blossom has not been released yet. This is what the first release brings. It runs on Apple silicon with macOS 14 or later. It is signed ad hoc and not notarized, so macOS asks you to allow its first launch in System Settings, under Privacy and Security. Most of it was not tried by hand with the real agents; the [roadmap](roadmap/README.md) says which parts.

### Added

- The notch becomes a control center for coding agents, CI pipelines and plugins. Agents appear as tiles beside the notch, with a badge for the one that needs you most.
- Permission requests and questions from an agent open a panel that never takes the keyboard by itself. Answer with a click, or with a key once the pointer has been there.
- A toast says when a session is done, fails or needs you, with an optional sound and a tap of the trackpad.
- Peek lists the sessions under the pointer, detail shows the steps of a turn and what the agent printed, and live shows the one session at work on both sides of the notch.
- A session of an agent is named after the first line of its first prompt and the repository it works in, `blossom · Fix the flaky notch tests`, with its branch beside it, and the sessions of one repository, its worktrees included, stack in one row. Its steps and live say what a tool does, such as `Edit reducer.rs` or the description of a command, never the command or what a file holds. Gemini CLI, the Cursor CLI and OpenCode give no prompt, so their sessions are named after the repository and the branch.
- A command bar, opened with a global shortcut, `⌥ Space` by default, searches the requests that wait for you, the sessions, the commands of your plugins and the actions of Blossom.
- Blossom includes adapters for Claude Code, Codex, Gemini CLI, the Cursor CLI, OpenCode, GitHub Copilot CLI, Kiro CLI and GitHub Actions, and runs them with a runtime it brings, so nothing else has to be installed.
- GitHub Copilot CLI shows in the notch: its sessions, the tool in use, its steps, its subagents, and when it waits for a permission or a question, which you answer in Copilot CLI. Connecting it writes a hooks file of Blossom's own, `~/.copilot/hooks/blossom.json`. It is written from the documentation of Copilot CLI and was not tried with a real one.
- The hooks of Claude Code end at once, posting and printing nothing, when Devin CLI, Grok Build or Trae runs them from the settings of Claude Code, and the adapter takes only payloads that carry the transcript Claude Code always sends, so the sessions of those agents do not show as Claude Code and their permission requests are not held. Hooks of Claude Code connected before this change need Repair in Settings > Agents. Not tried with those agents.
- Kiro CLI shows in the notch: its sessions, the tool in use, its steps and its subagents, and its permission prompts come to the notch first, to allow or reject there; one you leave for a minute goes back to the terminal. Connecting it writes a hooks file of Blossom's own, `~/.kiro/hooks/blossom.json`. It needs Kiro CLI 3.4.0 or later, is written from the documentation of Kiro and was not tried with a real one.
- The first launch introduces Blossom from the notch, finds the agents installed on the Mac and connects the ones you keep checked. Connecting writes Blossom's hooks into the configuration of each agent and keeps a copy of what it replaces; Disconnect in Settings > Agents takes them out again.
- Runs of GitHub Actions appear next to the agents, with their jobs as stages. Two or more runs of one repository stack in one row of peek and of the command bar, which opens in place with `↩` or a click.
- Plugins add an indicator, commands and a panel. They run in a sandbox and reach the network or your files only once you allow it. They can be written in Rust, AssemblyScript or JavaScript, and the repository ships status, branch, todos, usage, manifest, releases, news, outdated, linear, reviews, vercel, coins, which shows the prices of the cryptocurrencies you choose, weather, which shows the weather of the city you type, from Open-Meteo, clocks, which shows the time in the cities you choose, and countdown, which counts the days to a date you set. A plugin that needs a token, such as linear, reviews or vercel, gets it from the Keychain, where Blossom keeps it, and never sees it.
- A signed catalog offers plugins and newer adapters, from GitHub Pages of the repository, published whenever a change to them is merged. Blossom accepts only what its keys signed, and says so plainly while nothing is published yet.
- Settings, opened with `⌘,`, has General, Agents, Plugins, Shortcuts and About panes, in light and dark, with four accent colors.
- Install it with `brew install galfrevn/blossom/blossom` or from the archive of a release. It updates itself: Check for Updates… in Settings > About, and a check once a day when you turn that on. Run from Downloads or from a folder it cannot change, it says it cannot update itself there and asks you to move it to Applications.
- Blossom follows Reduce Motion and Increase Contrast, every control can be reached with the keyboard, and VoiceOver reads them.

[Unreleased]: https://github.com/galfrevn/blossom/commits/main
