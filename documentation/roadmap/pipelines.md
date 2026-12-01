# Phase 8: pipelines

## Goal

A CI/CD run shows up in the notch next to the agents: which stage it is in, whether it passed, where it stopped.

## The idea

A pipeline is a session with stages. It uses the tile, the badge and the panels an agent uses, and adds one thing: an ordered list of stages. See [../decisions/pipelines.md](../decisions/pipelines.md) and the design in [../design/panels.md](../design/panels.md).

Start after phase 6, which builds peek, detail and toast, and after phase 12, which gives services their logos.

## Out of scope

Acting on a pipeline from Blossom: re-running and cancelling open the service in the browser. Logs. Any service beyond the first.

## Tasks

### Stages in the core

- Layers: domain, application, protocol, infrastructure, bridge, adapter SDK, mock.
- A session may carry an ordered list of stages, each with a name and a status. The adapter of a CI/CD service announces that service the way an adapter announces an agent, and reports its runs as sessions. Follow the recipe for a new protocol message; decide there whether the manifest keeps one list or two, and say why.
- Running, done and failed mean for a run what they mean for an agent. A run that waits for a manual approval raises a request, like any agent.
- The mock gains a pipeline with four stages that advance on a timer and can fail at one.
- Done when: reducer tests cover a run advancing, finishing and failing at a stage; the bridge exposes the stages; the priority of the ear follows runs as it follows agents.

### Stages in the interface

- Layers: presentation, theme.
- Peek shows a run as a two-line row with its stage bar. Detail lists the stages as its steps. A toast for a failed run names the stage. Live shows a single running run as its stage and count.
- Done when: the mock's pipeline is readable in the four places, and the stage bar uses no state color.

### The first service

- Layers: a new adapter workspace.
- Research first, as phase 3 did: how the chosen service reports runs and stages to a local process, and what the user has to authorize. Write what you find in the specification before building.
- Done when: a real run on a real repository appears with its stages and its outcome.

## Questions for the owner

| Question | Why it matters |
|---|---|
| Which service first? GitHub Actions is the natural choice: this repository uses it. | It decides the research. |
| Which runs does Blossom show: every run of the repositories the user chooses, or only runs the user's agents triggered? | Too many runs would bury the agents. |
| How does the adapter authenticate with the service? | It needs a token the user grants, and Blossom must never store it in plain text. |
