# Study: can the Cursor CLI transcript tell that a session waits

## Goal

Say whether reading the transcript of a `cursor-agent` session would let Blossom show that the session waits for an approval or a question, which no hook of Cursor says ([cursor.md](cursor.md), "An approval can be neither answered nor seen").

## How it was researched

The method of [cursor.md](cursor.md): the installed bundle of `cursor-agent` 2026.03.30-a5d3e17 (`~/.local/share/cursor-agent/versions/2026.03.30-a5d3e17/`), searched with `grep` and read around each match, never run. No transcript of the user was opened. Marks: *bundle* names the file and the function or module, all in 2026.03.30; *documented* links the docs, which now live at `docs.grok.com`; *forum* links the thread and gives its date; *supposed* is an inference.

The installed bundle is eight months older than the newest release named on the forum (2026.11.05). It has no `turn_ended` line; the forum shows one from July 2026 on, so what later releases write comes from the forum only.

## 1. The file, its path and its lines

Confirmed:

- **Path.** `~/.cursor/projects/<slug>/agent-transcripts/<id>/<id>.jsonl`. `<slug>` is the folder of the workspace with every character that is not a letter or a digit turned into `-`, runs of `-` collapsed and trimmed. `<id>` is the conversation identifier passed through `encodeURIComponent`, with `%` turned into `_`, at most 200 characters. A subagent writes `agent-transcripts/<parent>/subagents/<child>.jsonl` (*bundle*: `index.js`, the utilities `getProjectPath`, `getSafeConversationId`, `TRANSCRIPTS_SUBDIR = "agent-transcripts"`; `357.index.js`, the module `agent-transcript/dist/paths.js`).
- **`transcript_path` of a hook** is the first of these files that exists: the nested `.jsonl`, the older flat `agent-transcripts/<id>.jsonl`, then the same two in `.txt`; `null` when none exists yet (*bundle*: `357.index.js`, `getTranscriptPathIfExists`, called by `executeHookForStep`). The documentation says `null` "if transcripts disabled" (*documented*: [hooks](https://docs.grok.com/build/agents-window/hooks)). The adapter's hooks match the field and drop it; it never reaches the socket ([../../adapters/cursor/hooks.json](../../adapters/cursor/hooks.json)).
- **Lines in 2026.03.30.** One JSON object per message: `{"role":"user"|"assistant","message":{"content":[...]}}`, where the content holds one `text` item (the text, with the thinking appended for the assistant) and one `tool_use` item per tool call with `name` and `input`. System messages and summaries are left out. Tool results are not written. No line carries a time, an identifier or a status (*bundle*: `357.index.js`, `agent-transcript/dist/index.js`, the functions that build a line and `writeFromStateFull`).
- **No `turn_ended` in 2026.03.30.** The string appears once in the whole bundle, as case 14 of the protobuf message `agent.v1.InteractionUpdate`, whose value `agent.v1.TurnEndedUpdate` carries only token counts (*bundle*: `index.js`). It is read in memory for usage and the end of the stream (*bundle*: `434.index.js`, the `turnEnded` cases) and written to no file.
- **How the file is written.** The CLI writer rewrites the whole file with `writeFile` (no append, no temporary file and rename) each time the server sends a checkpoint of the conversation, `conversation_checkpoint_update` (*bundle*: `874.index.js` and `156.index.js`, `cli-transcript-writer.ts`, `writeFromState`; `index.js`, `CheckpointController.run`). The call is not awaited: the session goes on while the file is written (*bundle*: `434.index.js`, the two `handleCheckpoint` handlers).

Reported for later releases (*forum*):

- `{"type":"turn_ended","status":"error","error":"[resource_exhausted] Error"}` ends a transcript of the CLI 2026.07.01-41b2de7 ([forum, 7 July 2026](https://forum.cursor.com/t/resource-exhausted-error-during-long-non-interactive-agent-runs-using-glm-5-2-max-and-kimi-k2-7-code/165010)).
- `{"type":"turn_ended","status":"success"}` in transcripts and subagent transcripts of the editor, Cursor 3.27.22 ([forum, 29 October 2026](https://forum.cursor.com/t/subagent-card-stays-running-after-turn-ended-transcript-files-split-into-two-desynced-paths-and-follow-up-resume-interrupt-calls-stall-for-minutes/176569)), and, written as "`turn_ended: success`", at the end of subagent transcripts of the CLI ([forum, 20 September 2026](https://forum.cursor.com/t/cli-tasks-pager-keeps-zombie-subagent-call-add-entries-on-grok-4-6/172448)).
- A user of the CLI quotes real rows with the same `role`/`message` shape and an assistant row whose `tool_use` is `AskQuestion` with the questions and options in its `input`, and adds that "some older sessions also had a control row like `{"type":"turn_ended","status":"success"}`" ([forum, 24 to 26 July 2026](https://forum.cursor.com/t/richer-agent-transcripts-lifecycle-data-for-observability-langfuse-stop-hooks/166592)). Whether `turn_ended` is written in every release since is not settled.
- A subagent transcript of the editor ended "on a mid-review assistant sentence with no turn_ended", and the last message and `turn_ended` were written together about five minutes after the interface showed the end; the writer "rewrites the whole file at each checkpoint" and "does not wait for the checkpoint write". Staff: "it isn't intended behavior" ([forum, 4 November 2026](https://forum.cursor.com/t/subagent-transcript-file-lags-the-ui-and-the-background-completion-notice-follows-the-file-not-the-ui/177321)).

So the claim holds in part: a `turn_ended` line with a `status` exists in releases from mid 2026, with the values `success` and `error` seen; it does not exist in 2026.03.30; and its status words differ from those of the `stop` hook, `completed`, `aborted` and `error` (*documented*). Whether an interrupted turn writes `aborted`, or anything, was not found.

## 2. Does anything say "waiting"

- **Approvals: no.** An approval is a promise in a store held in memory; asking adds an entry, notifies the interface and sends the telemetry event `cli.request.user_input.requested`, and writes nothing to disk (*bundle*: `434.index.js`, `pending-decision-store.ts`, `requestApproval`). The tool call it guards may already be in the transcript as a `tool_use`, but so is every tool that runs, and tool results are never written, so a pending approval and a running tool look the same (*bundle*, as above).
- **Questions: not reliably.** The server asks through `agent.v1.InteractionQuery`, case `ask_question_interaction_query` (*bundle*: `index.js`); the interface shows `askQuestionPrompt` (*bundle*: `434.index.js`); nothing is written when it opens. An `AskQuestion` `tool_use` can appear as the last line (*forum*, July 2026), but only once the server sends a checkpoint holding it, which the bundle does not decide (*supposed*: checkpoints come from the server), and the answer writes no result, so the line stays last until a later checkpoint. A last line naming `AskQuestion` could mean "asked", "answered and working" or "the transcript is behind" (*supposed*).
- **`turn_ended`: end of turn only.** It is written at the end of a turn, so during a wait it is absent by construction. It tells what the `stop` hook already tells Blossom ([cursor.md](cursor.md), "The events"), later and less surely: the write is not awaited, rewrites the whole file and has lagged minutes (*bundle*; *forum*, 4 November 2026). A `stop` hook that reads the tail may run before the line is there (*supposed*).

Reliability: none for approvals; for questions a guess whose delay is set by the server's checkpoints, unmeasured; for the end of a turn, nothing the `stop` hook does not give sooner.

## 3. What would have to be read, under the limits set for Claude Code

The limits set for reading the end of the transcript of a Claude Code session after `esc`, applied to Cursor:

- **Which file.** The adapter derives the path itself from what it already has, and never takes one from the socket: `$HOME/.cursor/projects/<slug of the folder>/agent-transcripts/<id>/<id>.jsonl`, with the folder from `beforeSubmitPrompt` and `<id>` the session identifier the hooks already send, checked against `[0-9A-Za-z._-]{1,64}`, so it is its own safe form. The hooks keep dropping `transcript_path`. Only the nested `.jsonl`; not the flat or `.txt` forms, not subagent files.
- **What it must be.** Opened with `O_NOFOLLOW` and checked with `fstat` on the descriptor: a regular file, owned by the user, no link at any step from `~/.cursor/projects` down (`lstat` of each part), so no FIFO, no device, no other user's file. `~/.cursor` itself may be a link the user made to a dotfiles folder; refusing it costs those users the feature, following it widens the trust to wherever it points. A decision.
- **How much.** The last bytes only, a fixed cap. The `turn_ended` line is short, about 40 bytes plus an error text, so 512 bytes suffice for it. An `AskQuestion` line holds the questions and options and the assistant's text and thinking before them, so no small cap is sure to reach `"name":"AskQuestion"`; the cap that would make the question guess work is the cap that reads more prose.
- **What it yields.** One boolean, from one marker on the last complete line, the line itself discarded. Nothing read leaves the process, is logged or kept; a read error is `false`.
- **What changes for Cursor.** The file holds every prompt in clear, the assistant's thinking and the input of every tool: commands, paths, edited text (*bundle*; *forum*, July 2026). It has no time per line, so freshness can only come from its modification time. It is rewritten whole and not atomically, so a read can meet an empty or half-written file (*supposed* from `writeFile`). Its format changed within 2026 and is not documented beyond `transcript_path` (*documented*). The editor writes to the same folder for its own conversations (*forum*, October 2026); a path built from the CLI session's identifier keeps them apart.

## 4. Options

| Option | What Blossom gains | Cost |
|---|---|---|
| A. Do nothing | Nothing; a waiting session keeps showing working, as [../../adapters/cursor/README.md](../../adapters/cursor/README.md) says | None |
| B. Tail-read at `stop` for `turn_ended` | A second source for the end of a turn and its status | The `stop` hook already gives it, sooner; first file read of the adapter; absent in 2026.03.30 |
| C. Tail-read at `preToolUse` or `postToolUse` | Nothing about waiting: no hook fires while the agent waits, which is the gap (*bundle*) | A read per tool, for no signal |
| D. Poll the tail while a turn is open, for an `AskQuestion` last line | A guess that a question waits | Questions only, not approvals; delay set by server checkpoints; false "waiting" after an answer; a larger cap reading prose; a timer per session; unverifiable without a signed-in run |
| E. Ask Cursor for a hook or a line when it starts waiting | The real signal | Nothing in Blossom; depends on Cursor (the question hook is an open bug since May 2026, [cursor.md](cursor.md)) |

**Recommendation: A, with E as the way forward.** The transcript has no marker written when the agent starts waiting for an approval, and only a late, ambiguous trace of a question; `turn_ended` repeats `stop`. Reading a file that holds every prompt for a guess that would mislead the notch is not worth it. No code. [cursor.md](cursor.md) keeps "Reading transcripts" out of scope, with this study as its reason. If Cursor adds a waiting line or hook, the limits of section 3 are the frame for reading it.

## Not verified

1. That releases after 2026.03.30 still write `turn_ended`, and with which status for an interrupted turn.
2. Whether a checkpoint, and so an `AskQuestion` line, reaches the file while the question is open, and how long after.
3. That the CLI and the editor share the line format; only the July thread names the CLI.

All need `cursor-agent` signed in, with a home folder of its own.

## Decisions for the maintainer

1. Confirm A: no transcript reading for Cursor, and the notch keeps showing a waiting Cursor session as working.
2. Record in [cursor.md](cursor.md) that the transcript has no waiting marker in 2026.03.30 and, per the forum, a `turn_ended` end-of-turn line in later releases, linking this study.
3. Whether to ask Cursor on the forum for a hook or a transcript line when an approval or a question opens (option E).
4. If a reader is ever built: derive the path from `$HOME`, the folder and the session identifier, never from the payload; and decide whether a `~/.cursor` that is a symbolic link is refused.
5. Whether D is worth a check by hand on a current release before closing the question; recommended only if E gets no answer.
