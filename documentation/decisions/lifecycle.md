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

- **A reason is one of eleven.** The command was not found; its package was not found, or not as its manifest says, see [packages.md](packages.md); it could not be started; it speaks another version of the protocol; its manifest could not be used; it brought more agents than the core keeps for one adapter; it did not introduce itself within thirty seconds; it stopped running; it listed more sessions than the core keeps for one adapter; it raised more pending requests than the core keeps for one adapter; it left 4 MiB of what the host wrote to it unread. The app turns a reason into a sentence. The core sends no text of its own.
- **Everything changes through the reducer.** The adapter host reports a manifest, which adapter a session belongs to and a stop as events. Turning on or off, adding, removing and starting again are intents.
- **A session belongs to the adapter that announced it.** The adapter host says so with an event after each session that starts, handed over together with it, and the adapter that claimed a session last owns it. A claim counts only for a session that exists and from an adapter that has a process, and it is forgotten when the session leaves. A session the user dismissed has not left: the core remembers it, the hundred dismissed last, so its claim stays, it comes back under its adapter when it works again, and it is forgotten with the other sessions of that adapter. Nothing is inferred from the agent of the session.
- **The notch starts and ends processes from what changed.** After every event a pure function compares the adapters before and after and says which to start and which to end, as `outcomes` does for requests. It ends one that was turned off or removed, and one the core stopped itself for passing a limit, never one that stopped by itself: that one has no process left. The notch tells the adapter host after it released the state.
- **Turning an adapter off, removing it or starting it again takes its sessions out of the state**, and their pending requests with them. For one that is turned off or removed while it runs, those requests are answered `cancelled` before its process is ended.
- **An adapter that stops by itself keeps its sessions** as they were, until the user starts it again, turns it off or removes it. The host withdraws its pending requests, as before.
- **A launch that fails is a stopped adapter**, not an error of the core. The core starts with whatever adapters do start.
- **Ending is asking first.** The host closes the standard input of the adapter, which the protocol says makes it exit, and kills it two seconds later if it is still there. An adapter the host stops itself, for its version or its manifest, is killed at once. When Blossom quits, the app asks the core to shut down: the host closes the input of every adapter at once and waits two seconds at most for all of them, then kills the ones that are left.
- **An adapter takes what it started with it.** Each adapter is started in a process group of its own. When its process exits or is killed, the host kills the rest of that group, before the process is reaped, so the group cannot be another's. A process the adapter moved out of its group is not touched.
- **Each launch has a number.** The notch gives it to the adapter host with the launch, and names it again to end that launch, so an order to end can never reach a later launch of the same adapter. Before an event reaches the reducer the notch checks, while the state is locked, that it comes from the current launch of its adapter: what a process says after it was ended, or after it was reported stopped, is dropped. A request it withdraws is the exception: the host mints request identifiers, so a withdrawal counts whichever launch reports it.
- **An adapter has limits.** It lists 128 sessions at most and has 32 pending requests at most. A dismissed session does not count, and bringing one back to the list counts as a new one. A session or a request past a limit is not taken: the core stops the adapter with the reason, keeps what it had, as for an adapter that stops by itself, and ends its process. The adapter host reads 500 lines a second at most from one adapter, after a burst of 1000 that fills again while the adapter is quiet; a faster adapter waits on its own output, and nothing it wrote is lost.
- **Adding takes a command line.** The core splits it into a program and arguments at white space, with single or double quotes around a word that has spaces. A line without a program, and a command that is already configured, add nothing.
- **The configuration stores the list.** Each adapter of the file gains `enabled`. The core writes the `adapters` list when the list or a switch changed, and only then.

## Consequences

- The Agents pane draws a projection, one row per adapter, and sends intents. It holds no rule.
- An adapter that crashes leaves its sessions in the notch as they were, which is what happened before this decision. Now the core knows that it stopped and why, and starting it again, turning it off or removing it clears them. Nothing in the notch says so. This part is provisional, for the maintainer to confirm: it is listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).
- Each adapter names its sessions and its agents in a namespace of its own, kept inside the core: before the reducer sees what an adapter reported, the notch writes its identifiers as `<adapter>/<identifier>`. Two adapters can use the same identifiers without touching each other's, and an adapter can only name the sessions it started and the agents it announced. What it reports about a session of another is about a session it does not have, and is ignored; a request in one is answered `cancelled`. Two adapters that announce the same agent show two agents.
- Removing an adapter takes the agents that only it announced out of the state. An agent that still has a session, listed or dismissed, stays.
- Which launch of an adapter is the current one is kept by the running notch, next to the state and not in it. It could move into the state, with the number minted by the reducer, and the rule about old launches would then be a reducer test.
- Each launch has a thread that reads it, one that writes to it, one that waits for its process to exit and ends its group, and one that waits thirty seconds at most for its manifest. Ending a launch starts a fifth, which waits two seconds at most for that exit and then kills.
- A stopped adapter is not started again by itself. The user starts it from the pane, or it starts with the next launch of Blossom.
- An adapter that does not answer `initialize` within thirty seconds of its launch is killed with its group and stopped for that. One that answers with something the host cannot read as a manifest, an error among them, is stopped for its manifest, or for its version when the answer names another one.
- Ending and killing reach the process Blossom started and its group. A process it started in another group, or in a session of its own, outlives it. While such a process keeps the input open without reading it, the thread that writes to the adapter can wait for good; while it keeps the output open the host keeps reading: for an adapter that was turned off, what it says is dropped; for one whose own process died, the adapter is not reported stopped until the other process closes the output.
- When Blossom is killed instead of quitting, nothing ends the adapters: each learns it from the end of its standard input, and what it started survives unless it ends that itself. Since an adapter has its own group, the interrupt of a terminal that runs Blossom no longer reaches it.
- Quitting waits two seconds at most on the main thread.
- An adapter that is off, and was never seen running since Blossom started, has no name and no tile: the manifest is not stored. The pane shows the name of its program.
- A command line is not a shell line: `~` is not expanded, there is no escape character, and a word that holds both kinds of quote cannot be written.
- Writing the list replaces the `adapters` of the file with the ones of the state. An adapter added to the file by hand while Blossom runs is lost at the next change made in the pane; a preference that changes does not touch the list. Keys of an adapter that the core does not know are kept as long as its command and arguments stay the same.
- Rejected: restarting a stopped adapter automatically. A command that fails at once would be started in a loop.
- Rejected: free text for the reason, such as the error of the system. It would reach the window without going through the String Catalog.
- Rejected: killing an adapter at once when it is turned off. It would never read the `cancelled` answers written just before.
- Rejected: reading from the agent of a session which adapter it belongs to. Two adapters can announce the same agent, and an adapter keeps the agents of its last manifest after it stopped, so turning one off would take the sessions of another.
- Rejected: keeping the adapters in the Swift app, with the core launching what it is told. The rules would be written once per platform.
