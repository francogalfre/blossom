# A plugin panel says a state, an amount and a page to open

**Status:** accepted

## Context

[contract.md](contract.md) gave the panel of a plugin four blocks: rows, chips, a code block and buttons. The views a developer wants from a plugin, the stages of a deploy, the jobs of a run, the checks of a pull request, issues, the status of services, how much of a limit is used, all need one of three things those blocks cannot say: the state of a line, an amount, and the page in the service to open. [../roadmap/blocks.md](../roadmap/blocks.md) writes each view with blocks and weighs every candidate. Each choice below is the most conservative option. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

- **A row may carry a state, from a closed set.** `status` is one of the five states of a stage, `pending`, `in_progress`, `completed`, `failed` or `skipped`, the words of the adapter protocol, and Blossom draws it with the status icon of a stage in detail. There is no "needs you", and the plugin never names a color.
- **A meter is a label, a value in words and a progress.** The progress is `completed` out of `total`, two whole numbers like the progress of a session, so there is no fraction to check for `NaN`, infinity or a negative. Without it the amount is unknown. The bar takes the colors of the stage bar, never a state color.
- **A link opens a page of a host the plugin may already reach.** `https`, a plain host with no user or port, printable ASCII, 256 characters at most, and its host one of the network hosts the plugin asked for and was granted, never the machine itself nor a host written as a number. The whole address is shown under its label, and it opens only from a click or `↩` after the pointer armed the panel and the pause of an answer passed.
- **The contract stays version 1.** The three are additions. A Blossom from before ignores a state on a row and refuses a panel with a meter or a link whole, as it refuses any block it does not know.

## Consequences

- The deploy, the run, the pull request without Merge, the issues, the error, the usage, the status of services, a queue of reviews, a limit of an API and a build all fit in a plugin panel, drawn with parts Blossom already has: the status icon of detail and the colors of the stage bar.
- Opening a page is something a plugin offers and the user does. It needs no capability of its own, because a host the plugin was granted could already receive anything the plugin puts in an address, unseen.
- A plugin that reads files and has no network cannot offer a link, even to a page that would be harmless.
- A plugin cannot say that something needs the user, and cannot draw an amount in a color.
- On a Blossom from before, a plugin that uses a meter or a link has no panel, and finds out only from the detail of the failure. Letting a plugin know which blocks its host draws is specified in [../roadmap/blocks.md](../roadmap/blocks.md), not built.
- Rejected: a state chip, which would put the words of a plugin in a state color. A catalog of icons, a separator, large figures and a sparkline, for the reasons in [../roadmap/blocks.md](../roadmap/blocks.md). A field of its own for the hosts a plugin opens, which would let a plugin without the network send what it read. A progress as a fraction between 0 and 1, which the adapter protocol does not use and which brings values to refuse that whole numbers cannot hold. Reading an unknown block as nothing, and a version 2.
- This replaces the consequence of [contract.md](contract.md) that a plugin cannot link to a web page from its panel.
