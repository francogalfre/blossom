# Blossom

Start with [`documentation/README.md`](documentation/README.md): it maps the product, the architecture, the decisions and the roadmap. This file holds the rules.

## What Blossom is

Blossom is an open source (MIT) macOS app that lives in the MacBook notch.
It is a control center for AI coding agents, CI/CD pipelines and plugins.
Anyone can bring their own agent or harness; nothing is tied to a vendor.

## Architecture

- **Layers.** `domain` → `application` → `infrastructure` and `presentation`. Dependencies point inward only.
- **Rust core** (`crates/`): `domain` (entities, value objects), `application` (state, reducer, use cases, ports), `infrastructure` (adapter host, plugin host, configuration storage), `protocol` (wire contracts), `bridge` (UniFFI facade). Nothing in the core depends on Apple frameworks.
- **Business rules live in the Rust core.** The Swift app (`apps/macos`) renders the state it receives and sends user intents back. It decides nothing.
- **Swift layers are separate targets**: `Bridge` (generated bindings and their wrapper), `Presentation` (SwiftUI views and the theme), `Platform` (AppKit: window, screen, updates) and the `Blossom` app target (entry point and composition root). An illegal import does not compile.
- **Composition roots.** One per side: `crates/bridge/src/core.rs` wires infrastructure into the application; `apps/macos/sources/application/composition.swift` wires the core, the views and the window.
- **External adapters** are separate processes that speak versioned JSON-RPC 2.0 over stdio, one message per line. Names and shapes follow the Agent Client Protocol where they overlap. The contract is `crates/protocol`; see `documentation/architecture/protocol.md`.
- **Included adapters** (`adapters/`, SDK in `sdks/adapter`) connect an agent in one of three ways: shell hooks merged into a file of the agent in JSON, TOML or YAML, one module of Blossom's own in the agent's folder of extensions, or the agent's own service. An agent whose hooks follow the format of Claude Code is a description of its tools and a template built by `hookTemplate` of the SDK, with a `HookDialect` where it differs; never fork `sdks/adapter/source/format`. See `documentation/decisions/connecting.md` and `documentation/decisions/module.md`. A new adapter adds its row to the table of `README.md` and its name to `apps/landing/src/lib/data/adapters.ts`.
- **Acting.** The host starts, prompts, cancels and closes a session only for an agent that declares the capability and that the user turned acting on for; the rules live in `crates/application/src/acting`. An adapter of a real agent declares a capability only after it was tried by hand against that agent. See `documentation/decisions/acting.md`.
- **WASM plugins** run in process inside an Extism sandbox, with network and file access off until the user grants it. The contract is `crates/protocol/src/plugin` for version 1, which is frozen, and `crates/contract` for version 2; see `documentation/architecture/plugins.md` and the guide in `documentation/plugins.md`.
- **Plugins in JavaScript** are one ES module run by the QuickJS engine Blossom embeds, pinned by hash in `crates/infrastructure/src/plugin/script/engine.rs`. Plugins can also be written in Rust (`sdks/plugin` for version 1, `sdks/second` for version 2) and in AssemblyScript (`sdks/assemblyscript`); see `documentation/decisions/javascript.md`.
- **Catalog.** Plugins and adapters of this repository are published as a signed index (`apps/catalog`, `crates/*/src/catalog`) on every merge to `main`. A published version is kept, never rebuilt: a change to the folder of a plugin or of an adapter needs a new version, and a change to a shared piece does not. Blossom trusts only the keys in `crates/infrastructure/src/catalog/keys.rs`; see `documentation/decisions/catalog.md`.
- **Updates.** The core decides whether a build may update itself (`crates/application/src/updates`); Sparkle only carries it out.
- **Landing.** `apps/landing` is the website of Blossom, a Next.js app that shares no code with the core or the app. Its code is under `src/`: routes in `src/app`, components in `src/components` (one folder per section in `components/sections`), everything that is not a component in `src/lib`, imported through `@/`. Its visual values are the tokens of `apps/landing/src/styles/globals.css`, and its interactive parts are shadcn/ui components on Radix, copied into `src/components/ui` with one-word file names. Its agents are listed in `src/lib/data/adapters.ts`, and its build fails when that list, the table of `README.md` and the adapters of `adapters/` disagree. Its documentation at `/docs` publishes `documentation/guide/`, the guides of the adapters and a short list of reference files, never the decisions or the roadmap; see `documentation/decisions/landing.md`.
- **Generated code** (`generated/`, `*.xcodeproj`) is never edited or committed. `project.yml` is the source of the Xcode project.

## Code rules

### Naming
1. **Long, descriptive, self-explanatory names. No abbreviations.** `configuration`, not `config`. `identifier`, not `id`. `request`, not `req`. `message`, not `msg`. `button`, not `btn`. `index`, not `i` (except in trivial closures). Booleans read as questions: `isExpanded`, `hasPendingRequests`, `shouldStealFocus`.
   - Exception: when a protocol or framework requires a specific name (for example `id` for Swift's `Identifiable`), satisfy it and keep everything else descriptive.
2. **File and folder names: one single word, all lowercase.** No hyphens, underscores, dots (other than the extension), or camelCase. Use folders to separate and group concepts instead of compound names.
   - Good: `notch/panel/window.swift`, `session/status.rs`, `transport/stdio.ts`.
   - Bad: `NotchPanelWindow.swift`, `session_status.rs`, `stdio-transport.ts`.
   - Types inside files keep their language conventions (`NotchPanelWindow` in Swift, `SessionStatus` in Rust); the folder path carries the context the short file name leaves out.
   - **Exceptions, only for files whose name is mandated by a tool:** `package.json`, `bun.lock`, `bunfig.toml`, `turbo.json`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Package.swift`, `project.yml`, `lefthook.yml`, `commitlint.config.ts`, `next.config.ts`, `not-found.tsx`, `README.md`, `LICENSE`, `CLAUDE.md`, `AGENTS.md`, `SKILL.md`, `.gitignore`, `.editorconfig`, `.oxlintrc.json`, `.oxfmtrc.json`, `skills-lock.json`, `Localizable.xcstrings`, and files inside `.github/` and `.claude/` that a tool requires. Package or crate names (for example `blossom-domain`) are not file names and may use hyphens.
   - Swift file names are unique within a target, not only within a folder.
   - **Exception for folders, only under `apps/landing/src/app`:** a route group in parentheses, which Next.js requires to share a layout without a segment in the URL: `(marketing)`, one leading underscore, which keeps a folder out of the routes, and dynamic route segments in brackets (`[slug]`, `[...slug]`, `[[...slug]]`). The rest of the name is still one lowercase word.
3. One primary type per file. If a file grows a second important type, give it its own file in the same folder.

### Clean architecture
1. Dependencies point inward only: `presentation` and `infrastructure` → `application` → `domain`. `domain` depends on nothing (no I/O, no serialization framework coupling beyond derives, no async runtime).
2. The application layer defines **ports** (traits / protocols). Infrastructure implements them. Composition happens in one place per app (the composition root).
3. The Swift app never contains business rules. It renders state from the core and sends user intents back.
4. Every boundary crossing uses explicit types; no `serde_json::Value` or `Any` leaking through layers.
5. Enforce boundaries with modules: separate Rust crates per layer, separate Swift packages or targets per layer, so an illegal import fails to compile.

### Lean and tidy code
1. **Write only what is needed now.** No speculative abstractions, no "just in case" parameters, options, protocols or generics, no layers that only forward calls. Add an abstraction when the second real use appears, not before.
2. **Delete what is not used.** Unused files, types, functions, imports, dependencies, assets, strings, feature flags and configuration are removed in the same change that makes them unused. Never comment code out; git keeps the history.
3. **No leftovers.** No debug prints, no temporary files, no placeholder code that is not part of the walking skeleton, no TODO without a linked issue number, no empty folders kept "for later".
4. **Leave every file tidier than you found it**: consistent ordering (types, then initializers, then public API, then private helpers), no duplicated logic.
5. **No comments in code.** Names, types and structure carry the meaning. If code needs a comment to be understood, rename or restructure it. Reasons that do not fit in a name go in the commit body or in `documentation/`.
6. **Dependencies are a cost.** Add a third-party dependency only when it saves substantial work and is maintained; prefer the standard library and platform frameworks. Every dependency added is justified in the commit body.
7. These rules are enforced by tooling (see Commands). A change that fails the unused-code or naming checks is not done.

### Privacy and safety
1. Where a session is listed, only three things of it are shown: the first line of its first prompt, the short description of a command and the name of a file without its folder. See `documentation/privacy.md`.
2. What a request would do (a diff, a command, a plan) lives only in the pending request, in memory, and reaches only the request panel and the row of that request in the inbox. Never log it, persist it or show it anywhere else.
3. A prompt leaves, and a session starts, only on an explicit gesture of the user. Nothing an adapter, a plugin or a session sends can fill a field or send it.
4. A hook command prints nothing, exits 0 and names every variable but `HOME` with a default (`${VAR-}`). A module inside an agent never awaits, imports only what the agent's runtime guarantees and swallows every error.
5. A value that comes from a hook or an agent never enters the text of a script or of a shell: scripts take parameters, programs take argv.
6. Blossom asks macOS for Automation only to go to the tab of a session. Accessibility stays rejected.
7. Never read or write the real files of the person who runs the repository to test something: tests use temporary folders and doubles, and no real agent is run.

### General
- Prefer clarity over cleverness. Small functions with one purpose.
- Quality bar for now is **minimal**: code must compile, format and lint cleanly. Add a few smoke tests for the core reducer; no snapshot tests yet.

## Design rules

- Every visual value (color, type, spacing, size, radius, motion) comes from `apps/macos/sources/presentation/theme/`. Views never use literal values.
- UI text uses SF Pro (the system font) with tabular numbers. Geist Mono is for code only.
- No glow and no shadows. State color lives only in badges, chips and borders.
- Agent identity color is never used for state.
- **Focus rule.** A panel that opens by itself never takes keyboard focus (`NSPanel` with `.nonactivatingPanel`). Single-letter shortcuts only work after an explicit interaction: hover, click or a global shortcut.
- A text field in the notch reuses the fields of `presentation/components/typing` and holds the keyboard through `takesTheKeyboard` in the region, as the command bar does. While it is typed in, no key answers.
- The order of what asks for attention is `Attention` in the core; every list reuses it.
- Times shown to the user are written with the words of the String Catalog, never with the relative formatters of the system.
- Respect Reduce Motion.
- Every interactive element is reachable by keyboard and labeled for VoiceOver.
- The app ships in English only, and every user-facing string goes through the String Catalog.

## Craft

- Motion uses the springs defined in the theme and runs at ProMotion refresh rates.
- Sounds are subtle and optional: request, done and failure.
- Trackpad haptics (`NSHapticFeedbackManager`) on open and approve.
- Light and dark themes with a configurable accent.

## Commands

Everything runs through `bun run` scripts. They call `turbo`, except the ones that start a plugin, write the index of plugins, run the catalog tool and ping IndexNow. Never use npm, npx, pnpm or yarn.

| Command | What it does |
|---|---|
| `bun install && bun run bootstrap` | Installs dependencies, the pinned Rust toolchain, xcodegen, periphery, cargo-machete and the git hooks |
| `bun run generate` | UniFFI bindings, protocol JSON Schema, the types of the AssemblyScript and JavaScript SDKs, Xcode project |
| `bun run build` | Builds every workspace, including the xcframework and the app |
| `bun run lint` | clippy, cargo-machete, oxlint, oxfmt, knip, tsc, swift-format, periphery and the naming check |
| `bun run format` | rustfmt, oxfmt and swift-format |
| `bun run test` | Rust, Swift and adapter tests |
| `bun run dev` | Runs the app with the mock adapter. A Debug build has its own identity, Blossom Development; see `documentation/contributing.md` |
| `bun run landing` | Runs the landing page of `apps/landing` at `localhost:3000` |
| `bun run indexnow` | Tells Bing, Yandex and the other IndexNow engines every address of the sitemap of the published site |
| `bun run plugin <name> [assemblyscript \| javascript]` | Starts a plugin in `plugins/<name>` from the template of that language, Rust by default |
| `bun run index [-- --check]` | Writes `plugins/index.json` and the table of `plugins/README.md` from the manifests, or checks them without writing |
| `bun run catalog build\|check\|verify\|key --private <path>` | Builds, checks and verifies the catalog in `apps/catalog` against the one published; signing is the job `sign` of the workflow, on every merge to `main` |
| `bun scripts/release.ts check [<tag>] --sparkle <version>\|pack <app> <folder> [<tag>]` | Checks that a release can be made and packs it; the release workflow runs both in a release |
| `Blossom.app/Contents/MacOS/Blossom --selftest` | Checks a built app without opening a window; exits 0 or 1 |
| `Blossom.app/Contents/MacOS/Blossom --uninstall [--remove-backups]` | Lists what Blossom put on the Mac and removes it after "yes" |

Tooling behind `lint`:

- **Rust**: `#![deny(unused, dead_code)]` in every crate, clippy with `-D warnings`, cargo-machete for unused dependencies.
- **TypeScript**: oxlint (unused variables and imports are errors), oxfmt, knip for unused files, exports and dependencies, strict `tsc`.
- **Swift**: warnings are errors, swift-format, periphery for unused declarations.
- **Naming**: `scripts/naming.ts` fails on any file or folder name that is not one lowercase word.

## Commits

Checked by commitlint in the `commit-msg` hook.

- Conventional Commits: `type(scope): subject`. English only. Everything lowercase: type, scope, subject and body.
- Types: `feat`, `fix`, `refactor`, `perf`, `style`, `docs`, `test`, `build`, `ci`, `chore`, `revert`.
- Scopes: `macos`, `domain`, `application`, `infrastructure`, `protocol`, `bridge`, `adapter`, `plugin`, `mock`, `claude`, `actions`, `codex`, `gemini`, `cursor`, `opencode`, `copilot`, `landing`, `theme`, `documentation`, `repo`, `ci`. Optional for repository-wide changes.
- Header of 72 characters at most, no trailing period, imperative mood (`add`, not `added`), ASCII letters only.
- **Never credit a co-author.** No `Co-Authored-By` trailer, for people or for agents, and no line that credits a tool in a commit or in a pull request.
- Merge, do not rebase, and never force-push. A merge commit needs a conventional message too: `chore(repo): merge main into <branch>`.
- The body justifies every dependency the commit adds.

Valid: `feat(macos): add non-activating notch panel`, `fix(protocol): reject unknown protocol versions`.
Invalid: `Added panel.`, `feat(notch): add panel`, `feat(macos): Add Panel`.

## Skills

Project skills live in `.claude/skills/`. Install more with `bunx skills add <source> --skill <name> --agent claude-code --copy`, never globally and never with `npx`, and read the `SKILL.md` before keeping it.

| Skill | Use it when |
|---|---|
| `blossom-conventions` | Writing, reviewing or moving any code in this repository |
| `turborepo` | Changing `turbo.json`, task pipelines or caching |
| `rust-skills` | Writing or reviewing Rust |
| `macos-notch-ui` | Working on the notch window, shape or positioning |
| `macos-build` | Building the app with `xcodebuild` or fixing build errors |
| `macos-settings-ui` | Building the settings window (its Liquid Glass parts need macOS 26; Blossom supports macOS 14) |
| `macos-auto-update` | Turning the Sparkle stub into real updates |
| `macos-release` | Notarization, DMG, appcast and Homebrew release |
| `swiftui-ui-patterns` | Composing SwiftUI views and choosing state ownership |
| `macos-app-design` | Checking that behavior is native: keyboard, accessibility, menus |
| `macos-design-guidelines` | Applying Apple's Human Interface Guidelines |
| `codebase-design` | Designing a module interface or deciding where a seam goes |
| `domain-modeling` | Naming domain concepts or recording a decision. The glossary is `documentation/product/glossary.md` and decisions go in `documentation/decisions/` |
| `git-guardrails-claude-code` | Setting up a hook that blocks dangerous git commands |
| `find-skills` | Looking for a skill that covers a new need |

## Definition of done

A change is done when all of this holds:

1. `bun run format` leaves no diff.
2. `bun run lint`, `bun run build` and `bun run test` pass through turbo.
3. The unused-code checks (clippy, cargo-machete, knip, periphery) and the naming check pass.
4. It follows the lean code rules: nothing extra, nothing unused, no comments.
5. It adds no hardcoded design value outside the theme.
6. The documentation it made untrue is updated in the same change.
7. A change a user would notice adds a line under Unreleased in `documentation/changelog.md`.
8. A change to the interface is checked in a real window, not only in a render: a window test that clicks and types, and the running app where it can be seen. Window tests wait for a condition and move the injected clock; they never sleep a fixed time.
9. A change that touches `bun.lock` passes the lint of every TypeScript workspace, not only its own.
