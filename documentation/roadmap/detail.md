# Specification: what detail and peek still need from the protocol

Not a phase. This is the contract to add before the rest of the detail panel can be built. Nothing here is built. It separates what is specified, and can be built as written, from what only the owner can decide; the decisions are at the end, and each task says which of them it waits for.

## Goal

The detail panel of [../design/panels.md](../design/panels.md) shows four things. The header is built. The other three, and one chip in peek, need data no message carries:

| Where | What it shows | What is missing |
|---|---|---|
| Peek, a row | A neutral chip before the trailing value, such as "3 subagents" | That number |
| Detail, context | Neutral chips in Geist Mono, such as the folder and the branch | The chips of a session |
| Detail, steps | Rows with a status icon, what happened, and its time | The steps of a turn and when each began and ended |
| Detail, output | The latest lines in a code block, the newest in primary | The latest lines a session printed |

## Scope

Four additions to `session/update`, each a variant of `sessionUpdate`, within protocol version `1`: an addition does not change the version. Each follows the recipes of [../architecture/overview.md](../architecture/overview.md), as `activity_update` did: the protocol crate, the translation in the adapter host, the domain, the reducer, the projection, the bridge record, the SDK, the mock, the view, the documentation.

## Out of scope

- The whole tool call of the Agent Client Protocol, with its content, its locations and its raw input. Detail shows a line per step, and the input of a tool may hold a secret.
- Anything the user can do to a step. Detail stays read-only apart from back and dismiss.
- Pipelines. Their stages could travel as steps; phase 8 decides that in [pipelines.md](pipelines.md), and nothing here settles it.

## Rules that hold for all four

- **Untrusted.** Every string but the text of output is cleaned by the host as a line, with `one_line` in the adapter host, the way a title is; output keeps its line breaks and its indentation and is cleaned as its section says. `one_line` cuts at 240 today; the context and the steps need it to take its limit as a parameter, and a limit counts Unicode scalar values with the ellipsis of the cut included. Every list is cut to its limit by the host; a longer one is not an error. The SDK cuts to the same limits before it sends, so an adapter does not pay for what the host would drop.
- **Whole state, not deltas.** Each message carries the whole of what it describes, so a lost message or an app that starts late cannot leave the notch out of step. The exception is output, which is appended.
- **What forgets what.** `session/closed` forgets all of it, and so does a second `session/started` for the same session, which replaces the session. A new turn, a session that becomes working after it was done or failed, forgets the steps and the output: the product text calls them "the steps of a turn". It keeps the context and the number of subagents: an adapter sends zero when its last subagent ends, and one that never does leaves the number in place, hidden while the session is not working and shown again when it works. No other status forgets anything, so the steps and the output of a turn that failed can still be read. A turn is only what the statuses say: an adapter whose session stays working from one prompt to the next, as Claude Code does while a subagent runs in the background, runs the steps and the output of both turns together.
- **A dismissed session keeps receiving.** The reducer applies these updates to a dismissed session as it does a status, through the lookup that finds both lists, and shows none of it until the session comes back.
- **Time comes from the host.** No message carries a time. The adapter host stamps the event when the message arrives, as it does for a status.
- **Invalid is dropped whole.** A message whose shape is wrong, a member missing or of the wrong type, a number outside its range, an unknown status of a step, is dropped like any invalid message, and what was shown stays.
- **Cost.** Every event builds a snapshot for the app. The SDK therefore sends at most four output messages a second for a session, joining what was printed in between, and sends a plan only when it changed. The host does not rely on that: it is a courtesy that keeps a noisy tool cheap. Before it sends a status, the SDK sends the output and the plan it is holding back, so nothing of one turn lands in the next; an adapter without the SDK follows the same order, as it sends a status before an activity.

## The four messages

### `subagents_update`

```json
{ "sessionUpdate": "subagents_update", "running": 2 }
```

- `running` is an unsigned integer of 32 bits: how many subagents of the session work now. Zero withdraws the number. A number outside that range makes the message invalid.
- A subagent is never a session and never a tile, see [../product/notch.md](../product/notch.md) under Subagents. This number is all the notch knows of them.
- Domain: `Session.running_subagents: u32`. Projection: `SessionRow.subagents`, present only above zero and only while the session is working; a row that is done, failed or needs you shows no chip even if the adapter never sent zero. *Choice of this specification:* the design says a session running subagents shows their number with no condition on its status; hiding it unless the session works follows [../product/notch.md](../product/notch.md), where a session is working while its subagents run.
- View: the neutral chip of the design, before the trailing value of the row, with the text from the String Catalog in singular and plural. Nowhere else.
- SDK: `reportSubagents(sessionId, running)`.

### `context_update`

```json
{ "sessionUpdate": "context_update", "context": ["blossom", "macos/detail"] }
```

- `context` is a list of short labels, in the order to draw them. An empty list withdraws them.
- In this order: each label is cleaned as a line and cut to 40, a label that is then blank is skipped, and the first 4 that remain are kept.
- The labels are opaque: the host does not know which one is a folder.
- Domain: `Session.context: Vec<String>`. Projection: `SessionDetail.context`. View: chips under the header, each on one line; a session without context draws no row for them.
- SDK: `reportContext(sessionId, context)`.

### `plan`

The update the Agent Client Protocol calls `plan`:

```json
{
  "sessionUpdate": "plan",
  "entries": [
    { "content": "Read the reducer", "priority": "medium", "status": "completed" },
    { "content": "Write the tests", "priority": "medium", "status": "in_progress" },
    { "content": "Run them", "priority": "medium", "status": "pending" }
  ]
}
```

- `status` is `pending`, `in_progress` or `completed`, as in the Agent Client Protocol, and `failed`, which Blossom adds and which is decision 4. Any other status makes the message invalid. `priority` may be missing and may be any string: the host does not read it. That departs from the Agent Client Protocol, where it is required; an ACP agent sends it and loses nothing.
- The message replaces the whole list. An empty list withdraws it.
- In this order: each content is cleaned as a line and cut to 240, an entry whose content is then blank is skipped, and the last 50 that remain are kept.
- **Time.** A step has two moments, both optional: when it began, the first message in which it was `in_progress`, and when it ended, the first message in which it was `completed` or `failed`. An entry of the new list inherits the moments of an entry of the list before when both have the same content, compared after cleaning and the cut; when several have the same content they are paired in order. Position does not count, so an entry inserted in the middle changes nothing for the others. An entry that goes back to `pending` loses both moments, and one that goes back from `completed` or `failed` to `in_progress` loses its end and keeps its beginning. A step that arrives already `completed` has no beginning and shows no time.
- **What the time of a step shows.** In progress: the time since it began, counting. Completed or failed: how long it took, from its beginning to its end, fixed. Pending: nothing, neither time nor text. The small dot and "waiting" of the design belong to the stages of a pipeline, not to steps.
- Domain: `Session.steps: Vec<Step>`, a step being its content, its status and its two moments. Projection: `SessionDetail.steps: Vec<StepRow>`, a row being `content: String`, `status: StepStatus` and `began_at` and `ended_at`, each an optional `EpochMilliseconds`; the view counts the time of a step in progress the way a row of peek counts the time of a working session, and the core does no counting. View: rows 28 tall with the icon of the status, in a list no taller than the list of peek, which opens scrolled so that the step in progress is in view; finished steps are secondary and the one in progress is primary, as the design says.
- SDK: `reportPlan(sessionId, entries)`.

### `output_update`

```json
{ "sessionUpdate": "output_update", "text": "running 62 tests\ntest result: ok\n" }
```

- `text` is appended to what the session printed in this turn. An empty `text` adds nothing.
- **In the adapter host,** before the event is made: a `text` longer than 64 KiB is cut to its last 64 KiB, at a character boundary, and marked as cut; the escape sequences of a terminal are removed: a control sequence, an escape and `[` up to the first character from `@` to `~`; an operating system command, such as a title or a link, an escape and `]` up to a bell or an escape followed by `\`; and any other escape with the one character after it. A sequence that the end of a `text` leaves unfinished is removed up to that end and is not carried into the next message, so a sequence split across two messages may leave its tail as text. A tab becomes four spaces; any other control character but the line feed and the carriage return is removed.
- **In the reducer.** A session keeps its finished lines and one unfinished line. The text is read in order: a line feed finishes the unfinished line; a carriage return followed by a line feed is a line feed; a carriage return alone empties the unfinished line, so a progress bar that redraws itself shows its last state; anything else is added to the unfinished line, up to 240 characters, and what does not fit is dropped until the line ends. A text that was marked as cut first finishes the unfinished line, and its own first line, which may be half a line, is dropped.
- A finished line is kept unless it is blank. Its trailing spaces go and its leading ones stay, because indentation means something in a code block; what hides or reorders text is dropped as in any line.
- Limits: the last 12 finished lines. The unfinished line is drawn after them, as the newest, and does not count among the 12.
- Event: `Event::SessionPrinted { session_identifier, text: String, is_cut: bool }`. Domain: `Session.output: Vec<String>` and `Session.unfinished_output: String`. Projection: `SessionDetail.output: Vec<String>`, the finished lines and then the unfinished one if it is not blank. View: the code block of the request panel, Geist Mono with ligatures off, each line truncated at its end and never wrapped, the newest in primary.
- SDK: `reportOutput(sessionId, text)`.

## Tasks, in the order to build them

Each is one pull request. The first four include the mock; none of them needs the Claude Code adapter.

1. **Subagents.** Layers: protocol, infrastructure, domain, application, bridge, SDK, mock, presentation. Waits for no decision. Done when: the mock shows the chip in a working row of peek, zero removes it, a row that completes loses it, and a number that is not an unsigned integer of 32 bits drops the message.
2. **Context.** Same layers. Waits for no decision. Done when: detail shows the chips of the mock under the header, a fifth label is not drawn, a blank one is skipped, and a session without context draws no empty row.
3. **Steps.** Same layers. Waits for decisions 2, 3 and 4. Done when: detail shows the steps of the mock; a step in progress counts and a finished one shows how long it took; inserting an entry changes no other time; a new turn empties the list; the list opens with the step in progress in view.
4. **Output.** Same layers. Waits for decisions 2 and 3. Done when: detail shows the last lines of the mock; a line completed by a second message is drawn once; a carriage return redraws the line; a colored line shows no codes; a text far above the limit does not slow the notch; a new turn empties it.
5. **Claude Code, subagents.** Layers: the Claude Code adapter. A count has to be designed: today the adapter knows only whether a stop left a subagent running. [adapter.md](adapter.md) records one trap, `/compact`, which fires a `SubagentStop` with an empty `agent_type` that is no subagent of the session. Two more have to be checked against a real session before the count is trusted: a stop without a start, and a subagent that is killed and never stops. Done when: the row of a session shows the subagents that run and none after they end, checked against a real session.
6. **Claude Code, context.** Waits for decision 1. No hook carries the branch, so the adapter would have to read the repository. Done when: what decision 1 says is drawn.
7. **Claude Code, steps and output.** Waits for decisions 2 and 5.

## Decisions the owner has to take first

1. **Context of a Claude Code session.** Is the folder a chip, and if so does it stay the title too? Without a title every row says "Untitled session", and live and the toast lose what they fall back on. The first prompt as title was already discarded for privacy. And may the adapter read the repository to find the branch?
2. **What may be shown on a screen someone else can see.** Steps and output put the words of the agent and what its commands printed in the notch. Is that always on, or behind a preference?
3. **The limits.** 50 steps and 12 lines of output are guesses made from the height of the panel.
4. **A step that fails.** `failed` is not a status of a plan entry in the Agent Client Protocol; it is one of its tool calls. Is it wanted here, or does a failed step stay `completed`?
5. **Steps and output for Claude Code.** Steps: its own todo list only, which needs research into which hook carries it, or one step per tool call with the name of the tool as its content, which repeats what live says? Output: nothing, the last message of the agent, or what the last tool printed?
