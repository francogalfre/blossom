# Specification: what detail and peek still need from the protocol

Not a phase. This is the contract to add before the rest of the detail panel can be built, written so that the task after it needs no more decisions than the ones listed at the end. Nothing here is built.

## Goal

The detail panel of [../design/panels.md](../design/panels.md) shows four things. The header is built. The other three, and one number in peek, need data no message carries:

| Where | What it shows | What is missing |
|---|---|---|
| Detail, context | Neutral chips in Geist Mono, such as the folder and the branch | The chips of a session |
| Detail, steps | Rows with a status icon, what happened, and its time | The steps of a session and when each began |
| Detail, output | The latest lines in a code block, the newest in primary | The latest lines a session printed |
| Peek, a row | How many subagents the session is running | That number |

## Scope

Four additions to `session/update`, each a variant of `sessionUpdate`, within protocol version `1`: an addition does not change the version. Each follows the recipe that `activity_update` followed: the protocol crate, the translation in the adapter host, the domain, the reducer, the projection, the bridge record, the SDK, the mock, the view, the documentation.

## Out of scope

- The whole tool call of the Agent Client Protocol, with its content, its locations and its raw input. Detail shows a line per step, and the input of a tool may hold a secret.
- Anything the user can do to a step. Detail stays read-only apart from back and dismiss.
- Pipelines. Their stages are steps and will use the same message; the rest is phase 8.

## Rules that hold for all four

- **Untrusted.** Every string an adapter sends is cleaned by the host as a line, the way a title is: what cannot be seen is dropped, control characters become spaces, it is trimmed and cut. Every list is cut to its limit by the host; a longer one is not an error. The limits below are the ones to build, and they are theme-independent numbers of the core.
- **Whole state, not deltas.** Each message carries the whole of what it describes, so a message that is lost, or an app that starts late, cannot leave the notch out of step. The exception is output, which is appended, because sending the last lines again on every line is the cost the limit is there to avoid.
- **Forgotten with the session.** `session/closed` forgets all of it. A new status forgets none of it: steps and output are what the user reads after a session failed.
- **A dismissed session keeps receiving.** The notch stores what a dismissed session reports and shows it when the session comes back, as it does for the status.
- **Time comes from the host.** No message carries a time. The host stamps what it needs when the message arrives, as it does for a status.
- **Invalid is dropped whole.** A message whose shape is wrong is dropped like any invalid message, and what was shown stays.

## The four messages

### `context_update`

```json
{ "sessionUpdate": "context_update", "context": ["blossom", "macos/detail"] }
```

- `context` is a list of short labels, in the order to draw them. Empty withdraws them.
- Limits: 4 labels, 40 characters each. A blank label is skipped.
- The labels are opaque: the host does not know which one is a folder. The adapter chooses what places a session.
- Domain: `Session.context: Vec<String>`. Projection: `SessionDetail.context`. The view draws chips; a label that does not fit is truncated in the middle, so the end of a branch name stays.
- SDK: `describeSession(sessionId, context)`.
- Claude Code adapter: the name of the folder in `cwd`, which today is the title, and the branch when a hook carries it. Whether the folder stays the title as well is a decision below.

### `plan`

The update the Agent Client Protocol calls `plan`, with its shape:

```json
{
  "sessionUpdate": "plan",
  "entries": [
    { "content": "Read the reducer", "status": "completed" },
    { "content": "Write the tests", "status": "in_progress" },
    { "content": "Run them", "status": "pending" }
  ]
}
```

- `status` is `pending`, `in_progress`, `completed`, and one Blossom adds, `failed`. `priority`, which the Agent Client Protocol also carries, is accepted and ignored.
- The message replaces the whole list. An empty list withdraws it.
- Limits: 50 entries, the last 50 when more arrive; 240 characters each.
- **Time.** The host keeps, for each entry, the moment its status last changed. Entries are matched to the ones before by position and content: an entry that keeps both keeps its moment, any other gets the moment of the message. So the time of a step is how long it has been in its status, counted by the host.
- Domain: `Session.steps: Vec<Step>`, a step being its content, its status and that moment. Projection: `SessionDetail.steps`, each with the icon of its status. Detail shows the last entries that fit and scrolls like a list of peek; finished steps are secondary and the one in progress is primary, as the design says.
- SDK: `planSession(sessionId, entries)`.
- Claude Code adapter: the list its todo tool maintains, when a hook carries it; otherwise one entry per tool call of the session, in progress at `PreToolUse` and completed or failed at the matching event after it. The second is a decision below.
- A pipeline sends its stages as entries. A stage that has not started is `pending`, which the design draws as a dot and "waiting".

### `output_update`

```json
{ "sessionUpdate": "output_update", "text": "running 62 tests\ntest result: ok\n" }
```

- `text` is appended to what the session printed. The host splits it into lines and keeps the last ones. A blank `text` adds nothing; there is no way to clear the output but `session/closed`.
- Limits: the last 12 lines, 240 characters each, and a message of more than 64 KiB is cut to its end before it is split, so a flood costs one message of work.
- Lines are cleaned as lines, with one difference: leading spaces stay, because output is drawn in a code block and indentation means something.
- An unfinished last line, one with no line break after it, is kept and completed by the next message.
- Domain: `Session.output: Vec<String>`. Projection: `SessionDetail.output`. The view draws the lines in Geist Mono, the newest in primary, and never scrolls: it shows what fits, newest last.
- SDK: `appendOutput(sessionId, text)`.
- Claude Code adapter: nothing at first. Its hooks carry the result of a tool, which is not what the user reads in the terminal, and may hold what the command printed about a secret. See the decisions below.

### `subagents_update`

```json
{ "sessionUpdate": "subagents_update", "running": 2 }
```

- `running` is an unsigned integer: how many subagents of the session work now. Zero withdraws the number.
- Limit: shown as it is up to 99, and as "99+" above.
- A subagent is never a session and never a tile, see [../product/notch.md](../product/notch.md) under Subagents. This number is all the notch knows of them.
- Domain: `Session.running_subagents: u32`. Projection: `SessionRow.subagents`, present only above zero, drawn in the row of peek after the title, and in the header of detail.
- SDK: `countSubagents(sessionId, running)`.
- Claude Code adapter: the count it already keeps to know whether a session still works after a stop.

## Tasks, in the order to build them

Each is one pull request and follows the recipes in [../architecture/overview.md](../architecture/overview.md).

1. **Subagents.** The smallest, and peek already has the place for it. Done when: the mock shows a number in a row of peek, zero removes it, and a number that is not an unsigned integer drops the message.
2. **Context.** Done when: detail shows the chips of the mock under the header, a fifth label is not drawn, and a session without context draws no empty row.
3. **Steps.** Done when: detail shows the steps of the mock with the time each has been in its status, a step that changes status starts its time again and the others keep theirs, and the list scrolls when it is taller than the limit of a list.
4. **Output.** Done when: detail shows the last lines of the mock, a line completed by a second message is drawn once, and a message far above the limit does not slow the notch.
5. **Claude Code.** What its adapter sends for each, after the decisions below.

## Decisions the owner has to take first

1. Does the folder of a Claude Code session stay its title once it is also a chip, or does the title become the first prompt, or nothing?
2. Steps for Claude Code: its own todo list only, or one step per tool call when there is no list? The second fills detail for every session and repeats what live says.
3. Output for Claude Code: nothing, the last message of the agent, or the result of the last tool? The last two may show what a command printed.
4. Are 12 lines of output and 50 steps the right limits? They are guesses made from the height of the panel.
5. `failed` as a status of a step is not in the Agent Client Protocol. Is it wanted, or does a failed step stay `completed` with the reason in its content?
