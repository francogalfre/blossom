# Privacy

Blossom is local-first: no account, no server of its own, no telemetry — what it shows stays on your Mac.

![Local-first privacy architecture of Blossom](/docs/privacy.jpg)

> [!TIP]
> **No accounts. No servers. No telemetry.** No analytics and no crash reporting either. Blossom reaches the network only when you ask it to: the catalog, a plugin you granted a host, an update check, or an adapter you added.

## The three things a session shows

Wherever a session is listed, only three things of it are ever drawn:

- **The first line of its first prompt**, cut to 60 characters, as its title. A prompt that starts with `/` or `!` titles nothing.
- **The short description the agent writes for a command**, as a step.
- **The name of a file a tool reads or writes**, without its folder, as a step.

The rest of a prompt, the path of a file, the other input of tools and what tools print are never shown. The text of a command, the change to a file and a plan appear only in the panel of the permission request that asks for them, and only while it waits.

## At a glance

| What | Where it lives | Leaves the Mac? |
|---|---|---|
| **Config** | `~/Library/Application Support/Blossom/configuration.json` and `state.json` next to it | Never |
| **Hooks & modules** | Blossom's own entries in the config file of each agent you connected, with a copy of the file from before every write | Never |
| **Request diffs** | Memory only, dropped the moment the request is answered | Never |
| **Git status** | Memory only; `git` runs read-only for three seconds at most | Never |
| **Network** | Only when you ask: catalog, granted plugin hosts, update check, adapters you added | Only then |

## Deep dive

- **[What Blossom reads & keeps](privacy/data.md)** — what is on disk, what never leaves memory, and how each adapter connects.
- **[Network & outbound connections](privacy/network.md)** — every connection it can make, and what never leaves.
- **[Removing Blossom & backups](privacy/uninstall.md)** — what `--uninstall` takes out, and what it keeps.
- **[macOS & plugin permissions](permissions.md)** — what it asks of macOS, and what a plugin may ask of you.

## Every connection it can make

Five, each opt-in: the signed catalog on GitHub Pages, the Sparkle update feed, the hosts you granted a plugin, your own `claude` when you turned plan limits or acting on, and any adapter you added. What each carries is in [Network & outbound connections](privacy/network.md).

## Removing it

`Blossom --uninstall` lists what it will remove and removes nothing until you type `yes`. The whole guide is in [Removing Blossom & backups](privacy/uninstall.md).
