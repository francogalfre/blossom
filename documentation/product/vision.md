# Vision

## What Blossom is

Blossom is an open source (MIT) macOS app that lives in the MacBook notch. It is a control center for AI coding agents, CI/CD pipelines and plugins.

People who work with coding agents run several at once, in terminals and editors they are not looking at. An agent that finishes, fails or waits for permission stays unnoticed until someone checks. Blossom puts that state where the eye already is, and lets the user answer without switching windows.

## Principles

These decide every trade-off. When a feature conflicts with one, the principle wins.

1. **Invisible until needed.** With nothing running, the notch looks exactly like the hardware. Blossom earns each pixel it lights up.
2. **Never steal focus.** Blossom may appear by itself; it may never take the keyboard by itself. The user is typing somewhere else.
3. **Bring your own agent.** Nothing is hardcoded to a vendor. Claude Code, Codex, Gemini CLI, Cursor or a private harness all arrive the same way: through an adapter.
4. **Native.** A real Mac app: AppKit and SwiftUI, system font, keyboard, VoiceOver, Reduce Motion.
5. **Calm.** No glow, no shadows, no decoration. Color means state, and only in small places.
6. **Open.** MIT, public protocol, SDKs for adapters and plugins.

## Endgame

The finished product does all of this.

### In the notch

- Shows every running agent session as a tile next to the notch, with one badge for the most urgent thing.
- Moves through its modes on its own or on request: `hidden`, `idle`, `live`, `toast`, `panel` (peek, request, detail, reply) and `command`. See [notch.md](notch.md).
- Lets the user answer a permission request or a question from the panel, with the keyboard or the pointer.
- Lets the user reply to a session, queue a message for when it stops, interrupt or stop it, and start a new one, for the agents where the user turned that on.
- Offers a command bar to act on agents and pipelines without leaving the current app.
- Shows CI/CD pipelines and their stages next to the agents that triggered them.

### Around it

- **Adapters** for the common agents, maintained in this repository, and an SDK and a public protocol so anyone can write one in any language.
- **Plugins** in WASM that add indicators, commands and panels without a release of the app.
- **Settings and onboarding** that take a new user from install to a first connected agent.
- **Distribution** through a Homebrew tap, with updates delivered by Sparkle. Releases are signed with a Developer ID and notarized, so a downloaded build opens after one confirmation.
- **Windows and Linux**, each with its own native interface on top of the same Rust core.

## What Blossom is not

- Not an agent. It runs none of the model calls and edits no code by itself. It may ask one of the user's agents to continue, stop or start a session, only for an agent where the user turned that on, and only with what the user typed; see [../decisions/acting.md](../decisions/acting.md).
- Not a terminal or an editor. It points at where the work happens, and never types into a terminal.
- Not a notification center. It shows state that changes, not a history of messages.
- Not tied to one vendor, now or later.

## Where it stands

A walking skeleton proves every layer connects. The roadmap holds the exact state and the order of what comes next: [../roadmap/README.md](../roadmap/README.md).
