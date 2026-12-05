# Vision

Blossom is an open source (MIT) macOS app that lives in the MacBook notch: a control center for AI coding agents, CI/CD pipelines and plugins.

![A cherry tree on a hill below distant mountains](/docs/vision.jpg)

People who work with coding agents run several at once, in terminals and editors they are not looking at. An agent that finishes, fails or waits for permission stays unnoticed until someone checks. **Blossom puts that state where the eye already is, and lets you answer without switching windows.**

## Principles

These decide every trade-off. When a feature conflicts with one, the principle wins.

1. **Invisible until needed.** With nothing running, the notch looks exactly like the hardware. Blossom earns each pixel it lights up.
2. **Never steal focus.** Blossom may appear by itself; it may never take the keyboard by itself. You are typing somewhere else.
3. **Bring your own agent.** Nothing is hardcoded to a vendor. Claude Code, Codex, Gemini CLI, Cursor or a private harness all arrive the same way: through an adapter.
4. **Native.** A real Mac app: AppKit and SwiftUI, system font, keyboard, VoiceOver, Reduce Motion.
5. **Calm.** No glow, no shadows, no decoration. Color means state, and only in small places.
6. **Open.** MIT, public protocol, SDKs for adapters and plugins.

## Endgame

The finished product does all of this.

**In the notch**

- **Every session** as a tile next to the notch, with one badge for the most urgent thing.
- **Every mode**, on its own or on request: `hidden`, `idle`, `live`, `toast`, `panel` and `command`; see [The notch](notch.md).
- **Every request** answered from the panel, with the keyboard or the pointer; see [Panels](panels.md).
- **Reply, queue, interrupt, stop and a new session**, for the agents where you turned that on; see [Acting](acting.md).
- **A command bar** to act on agents and pipelines without leaving the current app; see [Command bar](command.md).
- **CI/CD pipelines** and their stages next to the agents that triggered them.

**Around it**

- **Adapters** for the common agents, maintained here, and an SDK and a public protocol so anyone can write one in any language.
- **Plugins** in WASM that add indicators, commands and panels without a release of the app.
- **Settings and onboarding** that take a new user from install to a first connected agent.
- **Distribution** through a Homebrew tap, with updates by Sparkle. Blossom has no Apple Developer ID, so a downloaded build needs one approval in System Settings.
- **Windows and Linux**, each with its own native interface on top of the same Rust core.

## What Blossom is not

- **Not an agent.** It runs none of the model calls and edits no code by itself. It may ask one of your agents to continue, stop or start a session, only where you turned that on, and only with what you typed.
- **Not a terminal or an editor.** It points at where the work happens, and never types into a terminal.
- **Not a notification center.** It shows state that changes, not a history of messages.
- **Not tied to one vendor**, now or later.

> [!NOTE]
> Acting is what keeps the first point true: it stays off for every agent until you turn it on, and Blossom never types into a terminal to do it. See [../decisions/acting.md](../../decisions/acting.md).

## Where it stands

A walking skeleton proves every layer connects. The roadmap holds the exact state and the order of what comes next: [../roadmap/README.md](../../roadmap/README.md).
