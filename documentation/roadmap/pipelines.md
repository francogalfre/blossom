# Phase 8: pipelines

## Goal

A CI/CD run shows up in the notch next to the agents: which stage it is in, whether it passed, where it stopped.

## The idea

A pipeline is a session with stages. It uses the tile, the badge and the panels an agent uses, and adds one thing: an ordered list of stages. See [../decisions/pipelines.md](../decisions/pipelines.md) and the design in [../design/panels.md](../design/panels.md).

The stages in the core and the first service did not need to wait. The stages in the interface start after phase 6, which builds peek, detail and toast, and after phase 12, which gives services their logos.

## Out of scope

Acting on a pipeline from Blossom: re-running and cancelling open the service in the browser. Logs. Any service beyond the first.

## Tasks

### Stages in the core

- Layers: domain, application, protocol, infrastructure, bridge, adapter SDK, mock.
- A session may carry an ordered list of stages, each with a name and a status. The adapter of a CI/CD service announces that service the way an adapter announces an agent, and reports its runs as sessions. Follow the recipe for a new protocol message; decide there whether the manifest keeps one list or two, and say why.
- Running, done and failed mean for a run what they mean for an agent. A run that waits for a manual approval raises a request, like any agent.
- The mock gains a pipeline with four stages that advance on a timer and can fail at one.
- Done when: reducer tests cover a run advancing, finishing and failing at a stage; the bridge exposes the stages; the priority of the ear follows runs as it follows agents.

Built. The protocol gained the update `stages_update`, described in [../architecture/protocol.md](../architecture/protocol.md), and the manifest keeps one list: a service is announced in `agents`, see [../decisions/services.md](../decisions/services.md).

- The domain: a `Session` carries `stages`, each a `Stage` with a name and a `StageStatus`: pending, working, completed, failed or skipped. A session of an agent has none. A session may also carry a `WebAddress`, its page in the service, which `session/started` sends as `url`. Two rules live there: the current stage is the first that works, or else the first that has not started; the failed stage is the first that failed.
- The application: the event `StagesUpdated` replaces the stages of a known session and raises no toast and no cue. The status of a run comes from its adapter, never from its stages, so a stage that failed while others still run leaves the run working until the service says it failed.
- The projections: live carries the current stage of the one working session, with its position and the count of stages; a toast that says failed names the failed stage; detail carries the stages of its session. A toast that says done names no stage, even when one failed.
- The mock: `adapters/mock/source/pipeline.ts` is a second adapter that announces the service Nimbus CI. Its first run passes four stages, three seconds each; six seconds later a second run fails at the third, or at the stage from 1 to 4 its first argument names, and the stages after it are skipped. `adapters/mock/pipeline.json` runs it alone, so live shows the run; `bun run dev` is unchanged.

What the bridge exposes for the interface:

| Where | Record | For |
|---|---|---|
| `LiveSession` of `Mode.live` | `stage: CurrentStage?`, with `name`, `position` and `count` | Live shows a single running run as its stage and count |
| `Toast` | `stage: String?`, the failed stage when the badge is failed | A toast for a failed run names the stage |
| `SessionDetail` of `Panel.detail` | `stages: [Stage]`, each a `name` and a `StageStatus` | Detail lists the stages as its steps |
| `SessionDetail` of `Panel.detail` | `webAddress: String?`, the page of the session in its service, `https:` only | `↩` opens the run in the browser, where the user re-runs or cancels it |
| `Stage`, `StageStatus` | `pending`, `working`, `completed`, `failed`, `skipped` | The stage bar of a row in peek |

The rows of peek, which phase 6 built, do not carry the stages yet. Detail carries them in its `SessionDetail`, next to the row of its session; a row takes them when the interface needs it.

Not exposed yet, and needed by the design of [../design/panels.md](../design/panels.md): the name of a run with its branch, and the time of each stage. Phase 6 adds a title and a start time to every session in its open pull requests; the name and branch of a run can travel in that title, and the time of a stage would need a start and an end on each stage. Opening the web address is the app's to do: it needs no intent, because the core decides nothing about it.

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
