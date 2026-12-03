# A pipeline is a session with stages

**Status:** accepted

## Context

CI/CD runs belong in the notch for the same reason agents do: they work while the user looks elsewhere, and they finish, fail or wait. A second kind of object with its own tiles, badges and panels would double the interface.

## Decision

A run is a session that carries an ordered list of stages. Its service, such as GitHub Actions, has a tile like an agent has, in the same stack and under the same limit of three. Running, done and failed mean the same. A run needs the user only when it waits for an approval, and then it raises a request.

Blossom shows pipelines and does not drive them: re-running or cancelling opens the service in the browser.

## Consequences

- The reducer, the priority, the badge, peek, detail, toast and live work for pipelines with one addition, the stages.
- Live works for pipelines with one more rule: a session of an agent is live before a run, whichever worked longest, and a run is not live while a session of an agent needs you, so a run in the background never takes the place of an agent at work or the tile beside the amber badge. A session counts as a run once it carries stages.
- Stage bars use the text color. Only the status icon carries state.
- Agents and services compete for three tiles; the count absorbs the rest.
- Rejected: a separate pipelines area in the ear, and pipelines visible only inside peek.
