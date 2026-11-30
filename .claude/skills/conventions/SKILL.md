---
name: blossom-conventions
description: Naming, folder layout, layering, lean code, theme usage and commit format for the Blossom repository. Use whenever code is written, reviewed, renamed or moved in this repository, in Rust, Swift or TypeScript, and before creating any file or folder.
---

# Blossom conventions

`CLAUDE.md` states the rules. This skill shows how to apply them.

## Naming and folder layout

File and folder names are one lowercase word. The folder path carries the context; the type inside keeps its language convention.

| Language | Bad | Good | Type inside |
|---|---|---|---|
| Rust | `session_status.rs` | `session/status.rs` | `SessionStatus` |
| Rust | `adapter_host.rs` | `adapter/host.rs` | `StdioAdapterHost` |
| Swift | `NotchPanel.swift` | `window/panel.swift` | `NotchPanel` |
| Swift | `ThemeColors.swift` | `theme/colors.swift` | `ThemeColors` |
| TypeScript | `stdio-transport.ts` | `transport/stdio.ts` | `StdioTransport` |
| TypeScript | `protocolTypes.ts` | `protocol/session.ts` | `SessionStarted` |

When a name needs two words, the first word is a folder: `request/permission.rs`, not `permissionrequest.rs`.

Identifiers are long and unabbreviated:

Bad:

```rust
fn upd(sess_id: &str, cfg: &Config) {}
```

```swift
let btn = makeBtn(idx: i)
var expanded = false
```

Good:

```rust
fn update_session(session_identifier: &SessionIdentifier, configuration: &Configuration) {}
```

```swift
let button = makeButton(index: index)
var isExpanded = false
```

A name required by a protocol or framework wins, and only there: `sessionId` on the JSON-RPC wire maps to `session_identifier` in Rust with `#[serde(rename = "sessionId")]`.

One primary type per file. A small error or a private helper may sit next to the type it serves; a second type that other files import gets its own file.

## Where does this code go

| Layer | Path | Holds | Example |
|---|---|---|---|
| domain | `crates/domain` | Entities and value objects, pure rules about them. No I/O, no serde. | Whether a session status counts as finished |
| application | `crates/application` | State, the reducer, use cases, ports (traits). | Removing finished sessions when the user dismisses them |
| infrastructure | `crates/infrastructure` | Implementations of ports: processes, files, WASM. | Spawning an adapter and reading its output |
| protocol | `crates/protocol` | Wire types with serde and JSON Schema. No behavior. | The parameters of `session/update` |
| bridge | `crates/bridge` | UniFFI records and the facade. Maps application types to FFI types. | Turning a priority into the badge the app shows |
| presentation | `apps/macos/sources/presentation` | SwiftUI views and the theme. Renders, never decides. | Drawing a tile with the colors it was given |
| platform | `apps/macos/sources/platform` | AppKit and system APIs. Knows nothing about agents. | Measuring the notch of a screen |

Tests to decide:

- Would Windows or Linux need the same rule? It belongs in the Rust core.
- Does it touch a file, a process, a socket or the clock? Infrastructure, behind a port.
- Does it only map one shape to another across a boundary? The outer side owns the mapping.
- Is it a number or color a designer would change? The theme.

Dependencies point inward. A crate or target that needs something from an outer layer receives it through a port or as a parameter from the composition root.

## Lean code

Speculative abstraction, before:

```rust
pub trait SessionRepository {
    fn find(&self, identifier: &SessionIdentifier) -> Option<Session>;
}

pub struct InMemorySessionRepository {
    sessions: Vec<Session>,
}
```

After, while there is one implementation and one caller:

```rust
pub struct NotchState {
    pub sessions: Vec<Session>,
}
```

Parameters "just in case", before and after:

```swift
func place(over frame: CGRect, animated: Bool = false, screen: NSScreen? = nil)

func place(over frame: CGRect)
```

Unused code is deleted in the same change, never commented out or kept behind a flag. When the last caller of a function goes away, the function, its imports and its dependency go with it.

A forwarding layer is not an abstraction. If a type only calls the same method on another type, delete it and call the other type.

Code carries no comments. When something needs explaining, rename it or extract a function whose name says it. The reason for a decision goes in the commit body or in `documentation/`.

## Theme instead of literals

Every color, font, spacing, size, radius and animation is a token in `apps/macos/sources/presentation/theme/`.

Bad:

```swift
Text(initials)
  .font(.system(size: 9, weight: .semibold))
  .frame(width: 20, height: 20)
  .background(.black, in: RoundedRectangle(cornerRadius: 6))
```

Good:

```swift
Text(initials)
  .font(ThemeTypography.tileInitials)
  .frame(width: ThemeSizes.tile, height: ThemeSizes.tile)
  .background(ThemeColors.notch, in: RoundedRectangle(cornerRadius: ThemeRadii.tile))
```

A view that needs a value the theme lacks adds the token to the theme first. Agent identity colors arrive as data from the core and are the one exception; they are never used to express state.

## Commits

`type(scope): subject`, all lowercase, english, imperative, 72 characters at most, no trailing period, no co-author trailer.

| Message | Verdict |
|---|---|
| `feat(macos): add non-activating notch panel` | valid |
| `fix(protocol): reject unknown protocol versions` | valid |
| `chore: bump pinned toolchain` | valid, scope is optional for repository-wide changes |
| `Added panel.` | no type, capitalized, past tense, trailing period |
| `feat(notch): add panel` | `notch` is not an allowed scope |
| `feat(macos): Add Panel` | uppercase letters |
| `feat(macos): añadir panel` | not english |

The body is lowercase too and explains why. It justifies every dependency the commit adds.
