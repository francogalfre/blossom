# Blossom

Blossom is an open source (MIT) macOS app in the MacBook notch: a control center for AI coding agents, CI/CD pipelines and plugins, tied to no vendor. [`documentation/README.md`](documentation/README.md) maps the product, the architecture, the decisions and the roadmap.

The mechanical rules (names of files, comments, markers, prints, shadows, literal visual values, common abbreviations, unused code, crate attributes, commit messages, npm and rebase) are checked by `bun run lint`, `scripts/rules.ts`, commitlint and the hooks of `.claude/`. When one fails, fix the cause; never work around the check. This file holds what no check can see.

## Where things go

- The Rust core (`crates/`) holds every business rule: `domain` → `application` (state, reducer, use cases, ports) → `infrastructure`, with `protocol` for wire contracts and `bridge` for the UniFFI facade. The Swift app (`apps/macos`) renders the state it receives and sends user intents back; it decides nothing. Would Windows need the same rule? It belongs in the core.
- One composition root per side: `crates/bridge/src/core.rs` and `apps/macos/sources/application/composition.swift`.
- Adapters are separate processes speaking JSON-RPC 2.0 over stdio, one message per line (`crates/protocol`, `documentation/architecture/protocol.md`). An agent whose hooks follow the format of Claude Code is a description of its tools and a template built by `hookTemplate` of `sdks/adapter`, with a `HookDialect` where it differs; never fork `sdks/adapter/source/format`. A new adapter adds its row to the table of `README.md` and its name to `apps/landing/src/lib/data/adapters.ts`.
- The host acts on a session (start, prompt, cancel, close) only for an agent that declares the capability and that the user turned acting on for (`crates/application/src/acting`). An adapter of a real agent declares a capability only after it was tried by hand against that agent.
- A change to the folder of a plugin or an adapter needs a new version: a published version is never rebuilt.
- The landing (`apps/landing`) shares no code with the app; its visual values are the tokens of `src/styles/globals.css`, and `/docs` publishes `documentation/guide/`, never the decisions or the roadmap.

## Code

- Write only what is needed now: no speculative abstraction, parameter or generic; add one when the second real use appears. Delete what a change makes unused in the same change.
- Names are long and self-explanatory, beyond the abbreviations the lint knows; booleans read as questions (`isExpanded`). A file name is one lowercase word and the folder path carries the context; one primary type per file.
- Every boundary crossing uses explicit types: no `serde_json::Value` or `Any` through layers.
- A dependency is a cost: add one only when it saves substantial work, and justify it in the commit body.

## Privacy and safety

1. Where a session is listed, only the first line of its first prompt, the short description of a command and the name of a file without its folder are shown (`documentation/privacy.md`).
2. What a request would do (a diff, a command, a plan) lives only in the pending request, in memory, and reaches only the request panel and its row in the inbox. Never log, persist or show it anywhere else.
3. A prompt leaves, and a session starts, only on an explicit gesture of the user. Nothing an adapter, a plugin or a session sends can fill a field or send it.
4. A hook command prints nothing, exits 0 and names every variable but `HOME` with a default (`${VAR-}`). A module inside an agent never awaits, imports only what the agent's runtime guarantees and swallows every error.
5. A value from a hook or an agent never enters the text of a script or a shell: scripts take parameters, programs take argv.
6. Blossom asks macOS for Automation only to go to the tab of a session.
7. Tests never read or write the real files of the person who runs them: temporary folders and doubles, and no real agent is run.

## Design

- Every visual value comes from `apps/macos/sources/presentation/theme/`. UI text is SF Pro with tabular numbers; Geist Mono is for code only.
- State color lives only in badges, chips and borders; agent identity color is never used for state.
- A panel that opens by itself never takes keyboard focus (`.nonactivatingPanel`); single-letter shortcuts work only after hover, click or a global shortcut. A text field in the notch reuses `presentation/components/typing` and holds the keyboard through `takesTheKeyboard`.
- The order of what asks for attention is `Attention` in the core; every list reuses it.
- Respect Reduce Motion; every interactive element is reachable by keyboard and labeled for VoiceOver; every user-facing string goes through the String Catalog.

## Commands

Everything runs through `bun run` (never npm, npx, pnpm or yarn): `generate`, `build`, `lint`, `format`, `test`, `dev` (the app with the mock adapter), `landing`. The others are in `package.json` and `documentation/contributing.md`. Generated code (`generated/`, `*.xcodeproj`) is never edited; `project.yml` is the source of the Xcode project.

## Commits

Conventional Commits, checked by commitlint: `type(scope): subject`, lowercase, imperative (`add`, not `added`). Never credit a co-author or a tool, in a commit or in a pull request. Merge, never rebase or force-push; a merge commit reads `chore(repo): merge main into <branch>`.

## Done

1. `bun run format` leaves no diff; `lint`, `build` and `test` pass.
2. The documentation the change made untrue is updated in the same change.
3. A change a user would notice adds a line under Unreleased in `documentation/changelog.md`.
4. A change to the interface is checked in a real window: a window test that clicks and types, waiting for a condition and moving the injected clock, and the running app where it can be seen.
5. Skills are installed with `bunx skills add <source> --skill <name> --agent claude-code --copy`, and their `SKILL.md` is read before keeping them.
