# Peek groups its sessions by agent or by project, as the user prefers

**Status:** accepted. Asked for by the maintainer with an approved design on 2 December 2026. The order, the rule that folds a project, the branch of its header, the name of the group without a project, the keys and the place of the plan limits are provisional: see [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Context

Peek listed the sessions under their agent, and stacked two or more sessions of one agent with the same project. Someone who runs several agents and a pipeline on one repository saw it in three places. The design asks for a second way to group: by project, every agent mixed, with what needs the user first.

## Decision

- **A preference.** `peekGrouping`, `agent` or `project`, `agent` by default, is kept in the configuration with the other preferences and changed with `ChangePreference`. Peek shows a segmented control, "Grouped by" Agent and Project, under its first strip, and the key `G` switches it once peek has the keys. It is not state of the view: it outlives peek and restarts.
- **The core decides the order.** A project comes first when something in it needs the user, then when something works, then when something failed, then when all of it is done; within a project its sessions follow the same order; ties keep the order in which they appeared. The order is `Attention` in `crates/application/src/attention.rs`, which a later list of what needs the user can reuse.
- **A project** is the `project` the adapter sent, whatever the agent, so the runs of GitHub Actions join the repository they ran for. Sessions without one gather last, under "No project".
- **The header** says the project in bold and, in secondary, the branch most of its sessions are on, the first one on a tie, and how many sessions it holds: `blossom main · 3`. A row then shows its own branch only when it differs. The folder of the project is not shown: the core does not know it, and the protocol is not changed for it.
- **A row** leads with the tile of its agent, then the title of the session alone, since the header names the project, and at its trailing edge what the row of peek by agent shows: the time, the progress or the stage while it works, or the chip of its state.
- **Folded.** A project whose sessions are all done is one row: a chevron, the project, `1 session, done yesterday`. `↩` on it, or a click, opens it in place and closes it again, like the row of a project of one agent. A failed session keeps its project open. What is opened is forgotten when peek closes, as before.
- **Plan limits.** They belong to an agent, not to a project. Grouped by project, peek shows one line per agent that offers them, its tile, its name and `5 h 62% · week 31%`, above the first project, inside the list. So the user sees the same numbers in both groupings, and the line does not repeat under every project the agent works in.

## Consequences

- `Peek` carries a listing: the groups of agents, or the projects and the lines of limits. `PeekSelection` gains the folded project, and the arrows walk rows and folded headers across projects.
- The selection survives a switch when the row it is on is listed in the other grouping; on a header that the other grouping does not have, nothing is selected.
- Rejected: keeping the choice in the view, which forgets it at each peek; showing the folder, which needs a field the protocol does not carry; a line of limits under each project, which repeats it; hiding the limits when grouped by project, which loses them.
