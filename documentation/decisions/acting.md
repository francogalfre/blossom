# Blossom may ask an agent to continue, stop or start, only where the user turned it on

**Status:** accepted. It answers decisions 1 and 2 of [../roadmap/acting.md](../roadmap/acting.md); the other decisions of that study are provisional, under "Acting on sessions" in [../roadmap/README.md](../roadmap/README.md#provisional-decisions).

## Context

Until now Blossom only observed: it showed what agents did and answered the requests they raised. The approved design adds a reply to a finished session, a new session from the notch, and Queue, Interrupt and Stop on a session that works. [../product/vision.md](../product/vision.md) said Blossom "runs none of the model calls and edits no code" and is "not a terminal or an editor". The study [../roadmap/acting.md](../roadmap/acting.md) found that each of the six agents offers a way to be continued, interrupted or started by another program, and that the safe way differs from agent to agent.

## Decision

- **Blossom can act on sessions**, through the adapter of each agent: ask an agent of the user to continue a session with a prompt the user typed, to stop the turn it is working on, to start a session in a folder the user chose, and to close a session Blossom started. It never edits code itself and never types into a terminal.
- **Per agent, off by default.** Nothing of this happens for an agent until the user turns acting on for it. The choice is a preference of the user, kept with the adapter in `configuration.json`, under `acting`, by the agent's own identifier; it is not state of the machine.
- **Only what the adapter declares.** An agent declares in the manifest what its adapter can do for it, each apart: start sessions, continue one, cancel a turn. Blossom sends nothing an agent did not declare, and an adapter that declares nothing works as before.
- **Claude Code on the user's subscription.** When Claude Code gains this, its adapter starts the user's own, unmodified `claude`, signed in by the user, and never reads, passes or stores a credential of it. The screen says that it draws on the user's plan, and it is never on by default. Not built yet.

## Consequences

- A prompt only ever leaves Blossom from an intent of the user. No text of a plugin, a run of CI, another adapter or an agent becomes a prompt, and no request of an adapter makes the host send one.
- Each action costs the user what the agent costs: their plan, credits or keys. Blossom retries nothing by itself.
- Agents that Blossom starts live in the process group of their adapter and end with it, as everything an adapter starts.
- The vision, the privacy page and the permissions page say what Blossom may now do and what it never does.
- Rejected: staying an observer only, which leaves every screen of acting out; acting on by default, which would spend the user's plan without asking; typing into the terminal through Accessibility, a permission Blossom refuses to ask for; one switch for every agent, which turns on agents whose way of acting was never checked.
