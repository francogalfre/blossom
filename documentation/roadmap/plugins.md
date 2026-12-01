# Phase 9: plugins

## Goal

Someone adds a small thing to Blossom without a release of the app: a number worth glancing at, a command, a panel.

## The idea

A plugin contributes up to three things, and Blossom draws all of them. See [../decisions/contributions.md](../decisions/contributions.md), [../architecture/plugins.md](../architecture/plugins.md) for the host that exists today, and the design in [../design/panels.md](../design/panels.md).

| Contribution | Where it appears |
|---|---|
| An indicator | One chip at the foot of peek |
| Commands | A group in the command bar, under the plugin's name |
| A panel | Opened from one of its commands or from its indicator |

Start after phases 5, 6 and 7: plugins need the settings window, peek and the command bar.

## Out of scope

A registry or a store. Plugins that draw their own interface. Anything in the ear, and anything a plugin does by itself: toasts, opening panels, sounds.

## Tasks

### The contract

- Layers: protocol, plugin SDK, infrastructure.
- The plugin manifest says which contributions the plugin makes. Each one is an export the host calls: the indicator returns a label and a value; a command runs and may return a panel; a panel returns blocks. Blocks are the parts Blossom already has: a header, rows, chips, code and buttons. A plugin never returns markup, images or styles.
- Done when: the SDK lets an author write the three contributions, and a sample plugin with all three loads through the host.
- Built. The shapes, their version and their limits are in [../architecture/plugins.md](../architecture/plugins.md) and the choices in [../decisions/contract.md](../decisions/contract.md). The sample is `plugins/tally`. The host reads and checks the manifest; it calls the other exports with the next task.

### When the host calls a plugin

- Layers: application, infrastructure.
- Never by itself. The indicator is asked when peek opens, and not more often than an interval from the theme of timings; a command runs when the user picks it; a panel is asked when it opens. A plugin that takes too long is cut off and shown as unavailable.
- Done when: a plugin that never answers cannot stall peek or the command bar, and tests cover the timeout.
- Built in the core. The rule is in the application layer and the host carries it out, see [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/asking.md](../decisions/asking.md). The interval is the app's to time: it reports a signal, which the interface adds with the strip of indicators.

### Permissions

- Layers: application, infrastructure, bridge.
- A plugin starts in the sandbox that exists today: no network, no files, no clipboard. Each capability is a host function the manifest asks for and the user grants per plugin in settings. A capability that was not granted is not linked into the plugin.
- Done when: a plugin that asks for the network gets none until the user turns it on, and turning it off takes effect on the next call.
- Built in the core, for the network and for files: see [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/permissions.md](../decisions/permissions.md). The clipboard is not built. The switches are left, with the Plugins pane.

### Installing and managing

- Layers: infrastructure, presentation.
- Plugins live in one folder under Application Support. Settings gains a Plugins pane that follows the Agents pane: a list with the plugin's tile, name and what it asks for, a switch, and a way to add one from a file.
- Done when: adding, turning off and removing a plugin work without restarting, and a plugin that fails to load says why.
- The core is built: the folder, the list of plugins with their status in every snapshot, the settings in the configuration file, and the intents that turn a plugin on and off, add one from a file and remove one. See [../architecture/plugins.md](../architecture/plugins.md) and [../decisions/installation.md](../decisions/installation.md). The Plugins pane is left, with the words for each kind of failure.

### Drawing the contributions

- Layers: presentation, theme.
- The indicator strip at the foot of peek, the plugin's group in the command bar, and a panel built from blocks, each as the design specifies.
- Done when: the sample plugin's three contributions look like the rest of Blossom and use no value outside the theme.

## Questions for the owner

| Question | Why it matters |
|---|---|
| Which plugin does Blossom ship as the example? A token usage indicator is the obvious one. | The sample proves the contract. Built as a count, `plugins/tally`, while the owner was away: usage is read from the files of the user's agents. |
| May a plugin's indicator carry a state color? | Today only sessions do. Built without one while the owner was away. |
