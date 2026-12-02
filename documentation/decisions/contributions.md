# A plugin describes, Blossom draws

**Status:** accepted

## Context

Plugins exist so people can add small things without a release. Left free, each would bring its own look, its own interruptions and its own access to the machine.

## Decision

A plugin contributes up to three things: an indicator, commands and a panel. It describes them with the parts Blossom already has, and Blossom draws them. It never appears in the ear, never opens anything and never raises a toast by itself: the user asks, the plugin answers. The one exception is [alerts.md](alerts.md): a plugin the user granted Alerts may be woken at a time it set and say one line, drawn as a toast of the plugin. It starts with no network, no files and no clipboard, and each capability is granted by the user, per plugin.

## Consequences

- Every plugin looks like Blossom and cannot break the calm of the notch.
- The ear stays the place of agents and their state.
- Authors cannot build a custom interface. That is the price.
- The set of blocks a panel may use becomes a contract, versioned with the plugin manifest.
- Rejected: plugins that render their own views, and plugins that can notify.
