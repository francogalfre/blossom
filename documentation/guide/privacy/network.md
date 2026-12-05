# Network & outbound connections

Blossom makes five kinds of outbound connection, each of them opt-in, and nothing else.

| Connection | To | When | Carries |
|---|---|---|---|
| **The catalog** | `https://galfrevn.github.io/blossom/`, or the address `BLOSSOM_CATALOG` names | When you open the catalog in settings, press *Check the catalog* or *Refresh*, or install or update from it — never by itself | `GET` of `index.json`, `index.sig` and the files you add. No cookie, no identifier, a fixed user agent |
| **Updates** | `https://github.com/galfrevn/blossom/releases/latest/download/appcast.xml`, then the archive of that release | On *Check for Updates…*, and once a day while *Check for updates automatically* is on — off until you turn it on | A plain request with Sparkle's user agent. No profile of the system, no identifier, no cookie |
| **Plugins** | Only the hosts a plugin's manifest names and you granted, over `https` on port 443 | When the plugin is asked for its indicator, its panel or a command | What the plugin sends; posting needs a grant of its own, a token another |
| **Your own `claude`** | Anthropic, as you | Only with *Start command lines to read limits* or *Let Blossom act on the sessions of Claude Code* on, both off by default | Plan limits: at most once a minute while Claude Code is shown. Acting: what you typed, as in a terminal |
| **Adapters you added** | Whatever they reach, as you | While they run | GitHub Actions polls through your own `gh` every sixty seconds; hook adapters and extension modules use only their local socket; OpenCode's uses only the loopback |

> [!NOTE]
> **What never leaves your Mac.** Prompts, diffs, plans and file contents, session titles and steps, what a session changed, repository names and branches, your settings, plugin tokens, and the diagnostics text of **Settings → About**. No analytics, no telemetry and no crash report — and no server to send them to. GitHub sees the address of your Mac when you fetch the catalog or an update, as any site does.

> [!WARNING]
> **The catalog serves code.** A plugin from it runs in a sandbox; an adapter from it runs as you, outside the sandbox. Blossom trusts only the keys in its own `keys.rs`, and a package is pinned by the digest of its manifest.

> [!TIP]
> A development build, a build without the maintainer's key, and a copy running from where it cannot replace itself check for no update, and **Settings → About** says why. Jumping to a terminal and opening a link stay on this Mac: an Apple Event or a command line for the first, your browser for the second.
