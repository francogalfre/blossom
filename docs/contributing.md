# Contributing

## Setup

```sh
bun install
bun run bootstrap
```

Use Bun for everything: `bun install`, `bun run`, `bunx`. Never npm, npx, pnpm or yarn.

## Before you open a pull request

```sh
bun run format
bun run lint
bun run build
bun run test
```

A change is done when all four pass, it adds nothing unused, and it adds no design value outside the theme. `CLAUDE.md` holds the full code rules; they apply to people and agents alike.

The rules that surprise people most:

- File and folder names are one lowercase word. `session/status.rs`, not `session_status.rs`. The pre-commit hook checks it.
- No abbreviations in identifiers: `configuration`, not `config`.
- No comments in code. Rename or restructure instead, and put reasons in the commit body or in `docs/`.
- Unused code, dependencies and assets are removed in the same change that makes them unused.

## Commits

Checked by commitlint on every commit.

```
type(scope): subject
```

- Conventional Commits, in English, entirely lowercase: type, scope, subject and body.
- Types: `feat`, `fix`, `refactor`, `perf`, `style`, `docs`, `test`, `build`, `ci`, `chore`, `revert`.
- Scopes: `macos`, `domain`, `application`, `infrastructure`, `protocol`, `bridge`, `adapter`, `plugin`, `mock`, `theme`, `docs`, `repo`, `ci`. The scope is optional for repository-wide changes.
- The header has 72 characters at most, no trailing period, and uses the imperative mood: `add`, not `added`.
- ASCII letters only in the header.
- No `Co-Authored-By` trailer.
- The body justifies every dependency the commit adds.

| Message | Verdict |
|---|---|
| `feat(macos): add non-activating notch panel` | valid |
| `fix(protocol): reject unknown protocol versions` | valid |
| `Added panel.` | invalid: no type, capitalized, past tense, trailing period |
| `feat(notch): add panel` | invalid: unknown scope |

## Dependencies

A dependency is a cost. Add one only when it saves substantial work and is maintained. Prefer the standard library and platform frameworks.

## Writing an adapter

Read [protocol.md](protocol.md) and start from `adapters/mock`.
