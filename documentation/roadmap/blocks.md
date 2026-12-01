# More blocks for the plugin panel

## Goal

The panel of a plugin can say more and still look like Blossom: the stages of a deploy, how much of a limit is used, which service is down, the issues of the user with their state. The plugin describes with data, and Blossom draws with its theme.

## Where it starts

A panel is a header and blocks of four kinds: rows, chips, a code block and buttons. A plugin sends no markup, image, color, font or size, so every panel looks the same and none can pass for a request; see [../decisions/contributions.md](../decisions/contributions.md) and [../decisions/contract.md](../decisions/contract.md). The cost is that a state, an amount or a page to open cannot be said: a row can only write "Failed" in its value, in the same gray as everything else.

## The views it has to draw

From the views of the teaser in [concepts.md](concepts.md), and four more a developer would use. Each is written with the blocks it would take, and what the four blocks of today lack.

| View | With blocks | Lacks today |
|---|---|---|
| Deploy, the stages of one deploy | A header with the project and the branch; one row per stage with its state and its time as the value, `Build`, done, `42s`; a link to the deploy | The state of a row; a link |
| Workflow run, the jobs of one run | One row per job with its state and its time; a link to the run | The state of a row; a link |
| Pull request, checks, reviews and Merge | One row per check with its state; one row per reviewer, done for an approval, failed for changes asked, pending while waiting; a link to the pull request. Merge stays out: a button runs a command of the plugin, and merging from the notch breaks "Blossom shows, the service acts", [../decisions/pipelines.md](../decisions/pipelines.md) | The state of a row; a link |
| Issues assigned to the user | One row per issue: its title, its key and team as the second line, its state in words as the value and as a state, pending for one not started, working for one in progress, done, skipped for one cancelled; a link to the list | The state of a row; a link |
| Error, a new issue of an error tracker | A header with the error; rows for events, users, first and last seen; its message in the code block; a link to the issue. Raising it by itself stays out, as concepts.md says | A link |
| Usage, tokens and spend per agent | One meter per agent or project with its share of the day and the amount as its value; rows for the spend | An amount drawn as an amount |
| Status of services | One row per service with its state, done for working and failed for an incident; a link to each status page | The state of a row; a link |
| A queue of reviews | One row per pull request waiting for the user, pending, with its repository and its age; a link to the list | The state of a row; a link |
| A limit of an API | A meter with the requests used out of the limit and the amount in words; a row with when it resets | An amount drawn as an amount |
| A build in progress | One row per step with its state and time, and a meter for the step that works, with its count when the tool reports one and without it when it does not | The state of a row; an amount, also an unknown one |

Three things are missing, and only three: a state on a row, an amount, and a page to open. Everything else these views need, the four blocks already say.

## What is built

| Addition | What it holds | How it is drawn |
|---|---|---|
| `status` on a row | One of the five states of a stage: `pending`, `in_progress`, `completed`, `failed`, `skipped` | The status icon of a stage in detail, before the title: the working ring, the green check, the red cross, the tertiary dot |
| `meters`, a block | Meters, each a `label`, an optional `value` in words and an optional `progress`, `completed` out of `total` | A row with the label and the value, and a bar under it in the colors of the stage bar; without progress the bar is at half strength and still |
| `links`, a block | Links, each a `label` and a `url` | One raised line per link with its label and the whole address under it, opened in the browser by a click or `↩` |

The contract, the limits and what the host refuses are in [../architecture/plugins.md](../architecture/plugins.md); how each is drawn is in [../design/panels.md](../design/panels.md) and [../design/tokens.md](../design/tokens.md); the decision is [../decisions/blocks.md](../decisions/blocks.md).

## The candidates

| Candidate | Verdict | Why |
|---|---|---|
| Progress, a meter | Accepted as `meters` | An amount is the one thing a line of text cannot show at a glance. Its progress has the shape of the progress of a session in the adapter protocol, two whole numbers, so no fraction, `NaN`, infinity or negative can reach the host, and the core keeps `completed` at most `total` and `total` above zero. A meter without progress is one whose amount is unknown. Several sit in one block |
| A state | Accepted, as `status` on a row | A closed set of Blossom's, the five states of a stage, drawn with Blossom's icons and colors. The plugin names a state and never a color, and the set has no "needs you": amber stays with requests. A state chip was discarded: a chip in a state color with words of the plugin could say "Needs you" or "Look-alike", which the request panel says that way |
| Steps or stages | Folded into rows with a state | Rows with a state and a time as their value are the steps of a run in detail, with the same icon. A block of its own would draw the same thing twice |
| An icon | Discarded | The state already has its icon and the tile says who speaks. A catalog of symbols would add shapes a dialog of the system uses, a lock or a shield, and decoration that says nothing. The logos of the catalog name a product next to its own sessions, [../trademarks.md](../trademarks.md), not next to a line of a plugin |
| A paragraph | Specified, not built | Prose of several lines would serve the message of an error, but no plugin of the repository has prose to show, and the code block already holds a message. See below |
| Figures, two or three large numbers | Discarded | A label and its figure is a row with a value. A figure larger than the title of the panel would compete with the header, the one place the plugin says what the panel is |
| A separator | Discarded | Blocks stand 12 apart, and the hairline is the footer's |
| A heading of a section | Specified, not built | No plugin of the repository groups its rows yet. See below |
| A link | Accepted as `links`, under the rules below | Every view above ends in "open it in the service": Blossom shows and the service acts |
| A sparkline | Discarded | A plugin forgets everything each time its module is loaded again, so it cannot keep a series worth drawing, and no view above needs a trend |

## Links

A link is the one new action. It opens a page in the browser of the user, and only:

- **Where the plugin may already reach.** The host of the address is one of the hosts of the network the plugin has for that call, asked for and granted, and never `localhost`, a name under `.localhost` or a host whose last label is a number, such as `127.1`, `2130706433` or `0x7f.1`, which a browser reads as an address. A plugin that may reach a host can already send it anything in an address without the user seeing it, so a link to that host adds nothing it could send, and the user sees it before it goes. A plugin without the network has no link, so what it reads in files cannot leave through one. A field of its own for the hosts a plugin opens was discarded: it would let a plugin that only reads files send what it read, one click away.
- **Secure and plain.** `https://`, then a host name with no user, password or port, and a path, a query or a fragment; printable ASCII only, no space, 256 characters at most. No character outside ASCII can make one host look like another.
- **Seen before it opens.** The whole address is drawn under the label, wrapping and never cut, so nothing hides past its end, and VoiceOver reads it.
- **Never by itself.** It opens only from a click on it or `↩` on it, after the pointer armed the panel and after the pause of an answer, as a button runs its command. A panel that opens by itself takes no key, and a link is never opened by the plugin, by an answer or by a timer.

## Rules every block keeps

The tests check each.

- **The plugin never chooses a look.** No block carries a color, a font, a size, an image or a place. A key Blossom does not know, such as a color, is ignored; a state outside the five is refused.
- **State color is Blossom's.** The status icon takes the state color, as in detail; a meter, a link and everything else stay in the neutral colors of the notch. The identity color of an agent is never used, and a plugin tile has none.
- **Never a request.** What tells the request panel is its header, "<agent> needs permission" or "<agent> asks" with the tile of an agent and the "Needs you" chip, its source line, keycaps of letters and digits, the one light button "Allow once" and the footer "Keys answer only after you hover or click". A plugin panel keeps the neutral tile of its plugin, has no state chip, its buttons and links are raised and never light, no block has a keycap, no state is "needs you", and its footer says "Described by a plugin". No block, alone or with others, draws any of those.
- **Limits for everything.** Blocks and the items of a block, 32 at most, and one item at least; every text one plain line of 128 characters at most; an address of 256; a progress of whole numbers from 0 with `completed` at most `total` and `total` above zero. An answer that breaks one is refused whole, as today: nothing is cut to fit.
- **Tall panels scroll.** Past 320 the blocks scroll, as they do now.
- **Motion.** Nothing in the new blocks moves: an unknown amount is a still bar at half strength, so Reduce Motion has nothing to change.
- **Keyboard and VoiceOver.** `↑` and `↓` move through the buttons and the links in their order, `↩` runs a button or opens a link. A row says its state by name, a meter its label, its value and its percent or "In progress", and a link its label and the address it opens.

## Versions

This is version `1` of the contract with additions, as [../decisions/contract.md](../decisions/contract.md) allows: nothing that was valid changes meaning, and `contractVersion` stays `1`. A Blossom from before it:

- Reads a row with a `status` and ignores the state: the row draws its words, without the icon. A plugin that shows a state that matters also says it in words, in the value.
- Refuses a panel with a `meters` or a `links` block whole, as it refuses any block it does not know: the panel says "Unavailable", and settings has the detail, that the answer cannot be read. The plugin stays loaded, with its indicator and its commands.

Reading an unknown block as nothing stays discarded, for the reason contract.md gives: it would draw a panel its author never saw. Calling it version `2` was discarded too: a Blossom from before would not load the plugin at all, also when its panel uses none of the new blocks.

## Known gaps

A review of the links and of what a panel can pass for found these, left open:

- **The pause and new content.** The pause of an answer starts when the subject of the panel changes, and the subject of a plugin panel is the plugin, so the keyboard the command bar lent it stays while its content changes. A command that answers with a panel where a link sits under the pointer, after the pause of the panel ran out, takes the second click of a double click on a button. The selection of the keys is cleared when the content changes, so `↩` is not affected. Restarting the pause on new content, in the platform layer, would close it.
- **Opened by the system.** A link is handed to the system, as the page of a run in detail is, and the system gives an address an app claims, a universal link, to that app instead of the browser. Opening with the default browser by name would close it.
- **Who speaks.** The plugin writes the title and the subtitle of its panel, and a manifest may name a logo of the catalog, so a panel can be titled after an agent. What tells it is the caption of the first strip, the name of the plugin, its neutral tile, no keycap of a letter, no "Needs you" chip, the address under every link and the footer "Described by a plugin". Refusing the logos of agents for a plugin, and naming the plugin in the footer, would add to it.
- **Revoked while open.** Revoking the network of a plugin does not close a panel it showed. The Plugins pane is in settings, and moving the pointer there closes the panel, so a link to a host just revoked is not seen; the next answer is read with the new scope.

## Specified, not built

- **A paragraph.** A `text` block of prose, one plain line of 512 characters at most with no line feed, wrapping at body size in secondary. For the message of an error, or the description of an issue. Built with the first plugin that needs it.
- **A heading.** A `heading` block with one plain line of 128 characters at most, drawn as the caption of a group of the command bar. Built with the first plugin whose panel has groups.
- **The blocks a host draws.** The host passes, in what it gives `panel` and `command`, the kinds of block and the keys it draws, `{ "blocks": ["rows", "chips", "code", "buttons", "meters", "links"] }`, so a plugin can fall back for an older Blossom. A Blossom of today gives nothing, which a plugin reads as the four first blocks.

## Tasks

Each layer in one change, in the order of the data.

- **Contract.** `crates/protocol/src/plugin`: `status` on `Row`, the blocks `Meters` and `Links`, `Meter`, `Progress` and `Link`, the limit of an address, and the JSON Schema. Done when the schema carries them and the tests read and refuse each.
- **Host and core.** The host reads each against its limits and the scope of the call, and the core keeps a row's state, a meter's progress and a link's address. Done when the tests refuse every value at and past its limits, a state outside the five, an address of every bad form and a host the plugin was not granted.
- **Bridge.** The state of a row as the status of a stage, a meter with its progress and its fraction, a link with its address. Done when a snapshot carries them.
- **The app.** The three drawn with tokens of the theme only, the status icon shared with detail, links opened through the pause, keys and VoiceOver as above. Done when renders off screen of every block, in the light and dark schemes, match the design, and a test fixes that no state is "needs you", no control is light and no keycap is a letter.
- **SDK, harness, template.** The SDK exports the new types, the battery tries every plugin with numbers at their limits in its files and its answers, and the template shows a state. Done when every plugin passes.
- **Plugins.** `status` gives each service its state and a link to its page, `usage` draws the share of each project as a meter, and `releases` links each release. Done when their tests show the blocks.
