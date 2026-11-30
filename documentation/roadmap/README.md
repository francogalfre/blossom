# Roadmap

What exists, what comes next, and what only the owner can decide. The end state is in [../product/vision.md](../product/vision.md).

## State today

A walking skeleton. Every layer is connected, end to end, with the least code that proves it.

| Area | Works | Missing |
|---|---|---|
| Domain | Agent identity, session, request (permission with the options offered, and question), priority | Pipelines |
| Application | Notch state, reducer, ear and pending request projections, ports, the running notch, answering a permission request with the selected option or with `cancelled` | Modes beyond idle |
| Protocol | `initialize`, `session/started`, `session/update`, `session/request_permission`, JSON Schema | Questions, agent logos, error responses |
| Infrastructure | Adapter host over stdio, configuration file, plugin loading | Restarting adapters, reporting failures, resolving `PATH` |
| Bridge | Start, subscribe, send; a snapshot of the ear and the pending requests; bindings and xcframework | More FFI records as the state grows |
| macOS app | Non-activating panel on the measured or virtual notch that follows screen changes, agent tiles, badge, `+N`, the request panel that answers a permission request with a key or a click | Logos, every other mode, settings |
| SDKs | TypeScript adapter SDK, Rust plugin SDK | Published packages |
| Adapters | Mock with two agents, or five with `overflow.json`, that continues its script when its permission request is answered, and raises a second request from three agents on | Any real agent |
| Tooling | Format, lint, unused-code checks, naming check, hooks, CI | Release pipeline |

The core handles two intents, `DismissFinishedSessions` and `ResolveRequest`. The app sends `ResolveRequest` from the request panel. Nothing sends `DismissFinishedSessions` yet.

## Phases

In order. A phase is ready when its file says what done means. A phase marked blocked needs the owner first.

| Phase | Goal | State | Specification |
|---|---|---|---|
| 1. Idle | Finish what idle mode shows | done | [idle.md](idle.md) |
| 2. Requests | Answer a permission request from Blossom | done | [requests.md](requests.md) |
| 3. First real adapter | Connect one real agent | blocked: which agent | [adapter.md](adapter.md) |
| 4. Visual design | Apply the final design through the theme | blocked: design | none yet |
| 5. Settings and onboarding | Configure adapters without editing JSON | blocked: specification | none yet |
| 6. Remaining modes | `hidden`, `live`, `toast`, panel peek and detail | blocked: specification | none yet |
| 7. Command bar | Act on agents from the keyboard | blocked: specification | none yet |
| 8. Pipelines | Show CI/CD runs and stages | blocked: specification | none yet |
| 9. Plugins | Extension points, host functions, discovery | blocked: specification | none yet |
| 10. Distribution | Signing, notarization, Sparkle feed, Homebrew cask | blocked: accounts and keys | none yet |
| 11. Windows and Linux | Native apps on the same core | later | none yet |
| 12. Logos | Agents and plugins show their own logo | ready, after phase 2 | [logos.md](logos.md) |

Phases 1 and 2 can run in parallel. So can the core work of phase 3 once the agent is chosen.

## Picking a task

1. Take the first unclaimed task of the earliest ready phase.
2. Check the open pull requests: an open pull request that names the task is a claim.
3. Open a draft pull request named after the task before writing code.
4. Follow [../contributing.md](../contributing.md).

If a task turns out to need a product decision, stop, write the question under "Open questions" below in your pull request, and pick another task. Do not decide for the owner.

## Writing a phase specification

When the owner specifies a blocked phase, add a file here named after it, one lowercase word, with the same sections as [idle.md](idle.md): goal, scope, out of scope, tasks with acceptance criteria, and the layers each task touches. Link it from the table above.

## Open questions

Only the owner answers these. Each one blocks the work named next to it.

| Question | Blocks |
|---|---|
| What does the final visual design look like? | Phase 4, and the look of every new view |
| Which agent gets the first real adapter? | Phase 3 |
| May Blossom ship the logo of Codex and of the other products without a source? | Those products showing a logo instead of initials |
| What do `live`, `toast`, peek and detail show, and when does the notch switch mode? | Phase 6 |
| How does a question request travel in the protocol, and what can the user answer? | Questions |
| Is the pointer entering the request panel enough to arm its keys, or should it take a dwell or a click? | Nothing; the request panel |
| After an answer, the next request appears with the keys still armed, so a second press answers it. Should the keys pause or disarm when the shown request changes? | Nothing; the request panel |
| What happens when the options of a request do not fit one row? Four options with the labels of the design need more than the 380 of the panel. | Nothing; the request panel |
| How long may the description of a request grow before it scrolls, and what signals that there is more? | Nothing; the request panel |
| What gives way in the first strip of a panel when the notch is wide or the ear is full? | Nothing; every panel |
| When a request arrives while another was put off, which one does the panel show? | Nothing; the request panel |
| Should whether the request panel is open move into the core with the mode of phase 6, or earlier? | Phase 6 |
| Should a session leave the ear by itself when it finishes, or only when dismissed? | When the app sends the dismiss intent |
| Should Blossom sit above other notch apps? Today it is one level above the menu bar. | Nothing; visible when another notch app runs |
| How are adapter commands resolved for an app launched from Finder? | Phase 5 |
| What are the plugin extension points and host functions? | Phase 9 |
| Which bundle identifier, team and signing identity ship? `dev.blossom.macos` is used today. | Phase 10 |

## Known gaps

Not phases, but things a task nearby should fix or at least not make worse.

- An adapter that fails to start aborts the launch of the whole core, and the app shows an error and quits.
- An adapter that speaks another protocol version or sends an invalid manifest is dropped silently. The user is never told.
- An adapter that exits is not restarted, and its sessions stay in the notch. Its pending requests do not: the host withdraws them.
- Writes to an adapter block. An adapter that stops reading its standard input can hang the thread that answers it, including the one that sends intents.
- Agent and session identifiers are not namespaced by adapter. Two adapters can collide. Request identifiers cannot: the host mints them.
- The translation from wire messages to events has no tests of its own. Only the smoke tests of the adapter host pass through it.
- The TypeScript protocol types are written by hand and must be kept equal to `crates/protocol`.
- The universal release build of the core dominates build time, mostly because of Extism.
