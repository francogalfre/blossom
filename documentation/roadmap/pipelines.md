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
- The projections: live carries the current stage of the one working session, with its position and the count of stages; a toast that says failed names the failed stage; detail carries the stages of its session, through its row since the stages in the interface. A toast that says done names no stage, even when one failed.
- The mock: `adapters/mock/source/pipeline.ts` is a second adapter that announces the service Nimbus CI. Its first run passes four stages, three seconds each; six seconds later a second run fails at the third, or at the stage from 1 to 4 its first argument names, and the stages after it are skipped. `adapters/mock/pipeline.json` runs it alone, so live shows the run; `bun run dev` is unchanged. Since the interface task, its runs are named `CI`, on `main` and on `feature/stages`, and its stages are `Build`, `Test`, `Package` and `Deploy`.

What the bridge exposes for the interface:

| Where | Record | For |
|---|---|---|
| `LiveSession` of `Mode.live` | `stage: CurrentStage?`, with `name`, `position` and `count` | Live shows a single running run as its stage and count |
| `Toast` | `stage: String?`, the failed stage when the badge is failed | A toast for a failed run names the stage |
| `SessionRow` of `Peek` and of `SessionDetail` | `stages: [Stage]`, each a `name` and a `StageStatus` | The stage bar of a row in peek, and the steps of detail |
| `SessionRow` of `Peek` and of `SessionDetail` | `stage: CurrentStage?`: the current stage of a run that works or needs you, the stage where a failed run stopped, and none for a run that is done | `Test · 3 of 4` at the trailing edge of a row; "Stopped at Package" on its second line |
| `SessionRow` of `Peek` and of `SessionDetail` | `branch: String?`, sent with the title in `session_info_update` | The branch next to the name of a run |
| `Toast` | `isRun: Bool`, whether its session carries stages | The fixed line of a toast that says done |
| `SessionDetail` of `Panel.detail` | `webAddress: String?`, the page of the session in its service, `https:` only | `↩` opens the run in the browser, where the user re-runs or cancels it |
| `Stage`, `StageStatus` | `pending`, `working`, `completed`, `failed`, `skipped` | The color of a segment and the icon of a step |

Detail carried the stages in its `SessionDetail` until the rows of peek existed. They are on the row now, as decided in [README.md](README.md), and detail reads them from the row of its session.

The time of each stage is not exposed: see the next task. Opening the web address is the app's to do: it needs no intent, because the core decides nothing about it.

### Stages in the interface

- Layers: presentation, theme.
- Peek shows a run as a two-line row with its stage bar. Detail lists the stages as its steps. A toast for a failed run names the stage. Live shows a single running run as its stage and count.
- Done when: the mock's pipeline is readable in the four places, and the stage bar uses no state color.

Built. What the design asks and how it is drawn:

- **Peek.** A session with stages is a run, and its row has two lines. The first is its title, at body size, with its branch after it in secondary. The second is the stage bar, a segment per stage, 30 by 3, radius 2, 3 apart: a stage that completed or failed in the text color, the one that works at half of it, one that waits or was skipped at white 16%. When the stages do not fit the line, the segments and their gaps shrink alike, so the bar never leaves the row. At the trailing edge a working run shows its stage and its position, `Test · 3 of 4`, in place of its time. A failed run says "Stopped at <stage>" after the bar and carries the Failed chip; a run that needs you shows what its request asks there. VoiceOver reads the bar as "Stage 3 of 4", or as the number of its stages, "4 stages", when the run is at no stage.
- **Detail.** Under the header, the stages are the steps, one row of 28 each: the status icon of the stage, its name, primary for the stage the run is at or stopped at and secondary for the others, and at the trailing edge "waiting" for a stage that has not started, with a small tertiary dot for its icon, or "skipped". Past 224 points the list scrolls and follows the current stage. The footer adds `↩ open`, which opens the web address in the browser, when the session has one, after the same pause as dismiss.
- **Toast.** A toast that says a run failed names the stage it stopped at in its second line: "Stopped at Package". A toast that says a run is done, when the run has no title, says "The run finished".
- **Live.** A single working run shows the name of its current stage at live size, then its position, `2 of 4`, in secondary, in place of its time.
- **The protocol.** `session_info_update` gained an optional `branch`, carried through the domain, the reducer, the row of peek, the SDK (`nameSession(sessionId, title, branch)`), the mock and the GitHub Actions adapter, which names a run after its workflow, with its branch, both with the characters that act or hide shown as escapes. The mock names its runs `CI`, on `main` and on `feature/stages`, and its stages `Build`, `Test`, `Package` and `Deploy`.

Verified by reducer tests of the row of a run that works, failed, is done and needs you, a test of the translation for a branch, an adapter test for the name of a run, Swift tests of the geometry of the bar, renders of peek, detail, toast and live with the stages of the mock, and the app run with `adapters/mock/pipeline.json`, whose live and toasts were captured. Not verified with a real pointer: peek and detail in the app, and `↩` opening the browser.

Not built, and specified here: **the time of each stage**, which the design gives detail ("each with its time"). The host stamps every status with its own clock, so the time of a session is the host's. A stage would need the same, and a host clock is wrong for the first service: GitHub Actions is polled every sixty seconds, so a job that starts and ends between two polls would have no time, and a run that was already running when Blossom started would show the time since Blossom saw it. The right source is the service: `gh run view` gives `startedAt` and `completedAt` for each job. So the addition is a `startedAt` and a `completedAt` on each stage of `stages_update`, in milliseconds since the epoch, both optional; the core keeps them only when the start is not after the end and neither is later than its own clock, and gives detail the start of a working stage and the length of a finished one. That makes the adapter's clock a source of truth next to the host's, which nothing in the protocol does yet, so it is left for the owner to accept.

### The first service

- Layers: a new adapter workspace.
- Research first, as phase 3 did: how the chosen service reports runs and stages to a local process, and what the user has to authorize. Write what you find in the specification before building.
- Done when: a real run on a real repository appears with its stages and its outcome.

#### What the research found

The service is GitHub Actions, and the adapter reads it through `gh`, the GitHub command line the user already signed in to. Tested with `gh` 2.106.0 on 1 December 2026, read only, against `galfrevn/blossom` and public repositories: `oven-sh/bun`, `vercel/next.js`, `supabase/supabase`, `microsoft/vscode`, `denoland/deno` and `nodejs/node`. A statement marked *tested* was shown by a run of `gh`; one marked *documented* comes from the help of `gh` or from GitHub.

How a local process learns about runs:

- `gh run list --repo <owner/name> --limit <n> --json <fields>` prints the newest runs first, as a JSON list (*tested*). The fields the adapter asks for are `databaseId`, `attempt`, `status`, `conclusion`, `workflowName`, `headBranch` and `url`. `conclusion` is an empty string until the run completes (*tested*). The statuses `gh` accepts are `queued`, `in_progress`, `completed`, `requested`, `waiting` and `pending`; the conclusions `success`, `failure`, `neutral`, `cancelled`, `skipped`, `timed_out`, `action_required`, `stale` and `startup_failure` (*documented* in `gh run list --help`).
- `gh run view <id> --repo <owner/name> --json databaseId,attempt,status,conclusion,jobs` prints the jobs of the latest attempt, each with `name`, `status`, `conclusion`, `startedAt`, `completedAt`, `url` and its steps (*tested*). The jobs come in the order of the API, not of the workflow file: the four shards of one supabase run came as 4, 1, 2, 3 (*tested*).
- A run that waits for the review of an environment has the status `waiting`, and the job that waits has the status `waiting` and no steps (*tested* on a `vercel/next.js` run, with fifteen jobs that passed and one skipped). A run from a fork that waits for a maintainer to let its workflows run is `completed` with the conclusion `action_required` and has no jobs at all (*tested*).
- A run that failed on a mistake in its workflow file has no jobs either (*tested* on `nodejs/node`). The runs of this repository that the billing blocked have one job, `verify`, that failed in two seconds with no steps (*tested*).
- A cancelled run has the conclusion `cancelled`, and so do its jobs that had not finished (*tested*).
- For a run of a pull request, `gh run view` prints a hint on standard error about `gh event listen` (*tested*). Standard output carries only the JSON.
- `gh` exits with 0 on success, 1 on a failure such as a repository that does not exist (`HTTP 404`), and 4 when it is not signed in (*tested* with an empty `GH_CONFIG_DIR`). `gh auth status` exits with 1 when nobody is signed in (*tested*).
- Nothing pushes runs to a local process. `gh event listen` streams events, but it is a preview, it covers pull requests only, it reports a check suite when it completes and nothing about its jobs, and it creates a subscription on GitHub, which is a write (*documented* in `gh event listen --help`). Webhooks need a server GitHub can reach. So the adapter polls.
- GitHub allows 5000 requests an hour to a signed-in user (*documented* by GitHub, not tested). Each poll of a repository costs one list and one view per run that is not settled.

What the user has to authorize: nothing new. `gh auth login` stores the token in the keychain of the system, and the adapter never reads it, never prints it and never passes one. A private repository needs the `repo` scope, which `gh auth login` asks for by default (*documented*). The adapter writes nothing to GitHub: it calls only `gh run list` and `gh run view`.

What could not be known without inventing: the repository of the folder an agent works in. The protocol does not carry the folder of a session, and one adapter never sees the sessions of another, so the user names the repositories in the arguments of the adapter.

#### The adapter

Built in `adapters/actions`, a workspace with the commit scope `actions`. It announces the service GitHub Actions, with the `actions` logo, which the catalog holds back, so its tile shows initials, and watches the repositories its arguments name, written as `owner/name` or `host/owner/name`; a part made only of dots is refused. How to run it and the checks by hand are in [`adapters/actions/README.md`](../../adapters/actions/README.md).

- It finds `gh` in its `PATH`, then in `/opt/homebrew/bin` and `/usr/local/bin`, so it works when Blossom is opened from Finder. Without `gh`, or with no repository named, it says so on standard error and shows nothing. A `gh` that is not signed in fails every poll; the adapter says so once and shows nothing until it can read the runs.
- It runs `gh` with no standard input, with prompts and the update notice turned off, and gives it thirty seconds, after which it says that `gh` did not answer. It polls every repository one after the other, then waits sixty seconds, so two polls never overlap.
- Each poll lists the ten newest runs of a repository. An attempt of a run that finished before the first poll is never shown; a new attempt of the same run is. A run that runs or waits for a review is shown, also when it started before Blossom did, and so is a run that appears later, whatever its end. Every run it follows is viewed on each poll, also once it has left the ten newest, until it finished and its last stages were sent; then it is settled, forgotten, and costs nothing more. A followed run that GitHub no longer knows, whose view answers `HTTP 404`, is closed and forgotten too, and so is the attempt before a new attempt that was cancelled before any poll saw it. What a run is comes from its view, which is newer than the list. A run whose view fails is named in the log, and the other runs of the poll go on.
- A run is a session whose identifier is `<repository>/runs/<id>`, with the page of the run as its `url`. Its stages are its jobs, in the order `gh` lists them.

| GitHub says | The run | Its stage |
|---|---|---|
| `queued`, `requested`, `pending`, `in_progress` | working | `in_progress` for a job in progress; `pending` for one that has not started or waits |
| `waiting`, or the conclusion `action_required` | working, and a request to review it | |
| `success`, `neutral` | completed | `completed` |
| `failure`, `timed_out`, `startup_failure` | failed | `failed` |
| `cancelled`, `skipped`, `stale` | closed with `session/closed`, or never shown if it was not followed | `skipped`, and so is any other end of a job |
| a status or a conclusion it does not know | nothing changes | |

- A run that waits for a review raises one request each time it starts to wait, as for each environment that needs one. Its title is `Run <waiting jobs> of <workflow> on <branch> in <repository>`, with every control, format or separator character shown as its escape, since the author of a pull request chooses its branch, and its one option is Review in GitHub, of the kind `allow_once`. Choosing it opens the page of the run in the browser with `/usr/bin/open`, only when it is an `https:` address in printable ASCII, and the run then waits for the user, amber, until GitHub moves it. Approving or rejecting happens in GitHub. When the run moves on, the request is withdrawn if it is still pending.
- A run that runs again, a new attempt, starts its session again.

Verified by tests in `adapters/actions/tests`, with outputs of `gh` recorded from real runs as fixtures: a run in progress and the same run once it passed, a run that passed, one that failed with six jobs, one that failed with no steps, one that was cancelled, one that waits for a review, one that waits for a maintainer, and the lists that hold them. On top of them the tests follow a run that leaves the ten newest, a new attempt of a run that finished before the adapter watched, a run whose view fails, a run GitHub no longer knows, a new attempt cancelled before any poll saw it, and a title with characters that act or hide. Where a test needs a run in a state that was not recorded, such as the run in progress back in a list, a new attempt, or a run that leaves its review, it changes the recorded list and view in the test itself. The tests run no `gh` and reach no network.

Verified by hand on 1 December 2026, read only, by running the adapter with a program in the place of Blossom: it announced the service; with `galfrevn/blossom` it showed nothing, since every run had finished; with `microsoft/vscode` it started a session for a run in progress with its stage `in_progress`; with `denoland/deno` it raised a request for each of two runs of a fork that waited for a maintainer; a run of `oven-sh/bun` that appeared between two polls was shown with its stages and its outcome; a repository that does not exist logged the `HTTP 404` of `gh` once; `gh` with an empty configuration logged that it is not signed in and showed nothing; an argument that is not a repository was refused.

Not verified: the tile, the toast and the request in the notch with a real run, choosing Review in GitHub, and a run of the user's own repository from start to end, which would need Actions to run. "Checks by hand" in [`adapters/actions/README.md`](../../adapters/actions/README.md) says how.

## Decided while the owner was away

The owner's questions, answered by the agent that built the phase, the most conservative way. Each row is in "Decided while the owner was away" of [README.md](README.md) with how to undo it.

| Question | Decision |
|---|---|
| Which service first? | GitHub Actions. |
| Which runs does Blossom show? | Every run of the repositories the user names that runs, waits for a review, or starts while Blossom watches. Not the runs that finished before. |
| How does the adapter authenticate with the service? | It does not: it calls the user's own `gh`, already signed in, and never holds a token. See [../decisions/actions.md](../decisions/actions.md). |
