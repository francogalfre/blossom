# The core keeps the adapters, and says why one stopped

**Status:** accepted

## Context

The core launched every adapter of the configuration once, when it started, and knew nothing about them afterwards. An adapter that could not be started aborted the launch of the whole core. One that spoke another protocol version or sent a manifest the host could not use was dropped without a word, and one that exited left its sessions in the notch for good. The Agents pane of settings has to list the adapters, turn each on and off, add one and remove one, and say why one stopped. Those are rules, and Windows and Linux will need the same ones.

## Decision

The adapters are part of the notch state. Each one has an identifier the core gives it, its command, and a status:

| Status | Means | Has a process |
|---|---|---|
| off | The user turned it off. The configuration keeps it. | no |
| starting | It was launched and has not sent its manifest. | yes |
| running | Its manifest arrived. It has a name and agents. | yes |
| stopped | It should run and does not, with one reason. | no |

- **A reason is one of five.** The command was not found; it could not be started; it speaks another version of the protocol; its manifest could not be used; it stopped running. The app turns a reason into a sentence. The core sends no text of its own.
- **Everything changes through the reducer.** The adapter host reports a manifest and a stop as events. Turning on or off, adding, removing and starting again are intents.
- **The notch starts and stops processes from what changed.** After every event a pure function compares the adapters before and after and says which to start and which to stop, as `outcomes` does for requests. The notch tells the adapter host after it released the state.
- **An adapter without a process has no sessions.** When one is turned off, removed or stops, the sessions of its agents leave the state, and their pending requests with them, answered `cancelled` while the adapter can still read.
- **A launch that fails is a stopped adapter**, not an error of the core. The core starts with whatever adapters do start.
- **Stopping is asking first.** The host closes the standard input of the adapter, which the protocol says makes it exit, and kills it two seconds later if it is still there.
- **What a process said after it was told to stop is dropped.** Each launch has a number. The notch checks it, while the state is locked, before an event of that launch reaches the reducer.
- **Adding takes a command line.** The core splits it into a program and arguments at white space, with single or double quotes around a word that has spaces. A line without a word, and a command that is already configured, add nothing.
- **The configuration stores the list.** Each adapter of the file gains `enabled`. The core writes the `adapters` list when the list or a switch changed, and only then.

## Consequences

- The Agents pane draws a projection, one row per adapter, and sends intents. It holds no rule.
- An adapter that crashes takes its sessions out of the notch instead of leaving them there for good. Nothing in the notch says so; the pane does. The owner did not decide this: it is listed in [../roadmap/README.md](../roadmap/README.md) under "Decided while the owner was away".
- Sessions belong to an adapter through their agent, because identifiers are not namespaced by adapter, a known gap. Two adapters that announce the same agent identifier share its sessions, and turning one off removes them all.
- A stopped adapter is not started again by itself. The user starts it from the pane, or it starts with the next launch of Blossom.
- An adapter that never answers `initialize` stays starting. Nothing measures how long. One that answers with something the host cannot read as a manifest, an error among them, is stopped for its manifest.
- Stopping ends the process Blossom started. A process that one started itself and that keeps its output open is not killed with it; what it says is dropped.
- An adapter that is off, and was never seen running since Blossom started, has no name and no tile: the manifest is not stored. The pane shows the name of its program.
- Writing the list replaces the `adapters` of the file with the ones of the state. An adapter added to the file by hand while Blossom runs is lost at the next change made in the pane; a preference that changes does not touch the list. Keys of an adapter that the core does not know are kept as long as its command and arguments stay the same.
- Rejected: restarting a stopped adapter automatically. A command that fails at once would be started in a loop.
- Rejected: free text for the reason, such as the error of the system. It would reach the window without going through the String Catalog.
- Rejected: killing an adapter at once when it is turned off. It would never read the `cancelled` answers written just before.
- Rejected: keeping the adapters in the Swift app, with the core launching what it is told. The rules would be written once per platform.
