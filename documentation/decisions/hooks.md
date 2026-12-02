# Claude Code sends the folder, its tool calls and its subagents, and no output

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions). It answers decisions 1 and 5 of [../roadmap/detail.md](../roadmap/detail.md) with the option that changes least. The exception for a turn interrupted with `esc`, at the end, was decided by the maintainer on 1 December 2026; its limits are provisional. The context and the names of the steps were replaced on 2 December 2026 by [names.md](names.md): the context is the branch, the title the first line of the first prompt, and a step says what the call does.

## Context

The protocol carries the context, the steps, the output and the subagents of a session. The Claude Code adapter learns about a session only from its hooks. The specification left two questions: whether the folder is a chip and stays the title, and whether the adapter may read the repository for the branch; and what Claude Code sends as steps and as output.

## Decision

- **Context.** Replaced by [names.md](names.md). It was: the name of the folder of the session, made visible as the title is, and nothing else. The folder stays the title, so peek, live and the toast keep what they fall back on, and nothing new is shown on a screen someone else can see. The adapter reads no repository and no file, apart from the end of the transcript below: there is no branch.
- **Steps.** One step per call of a tool of the session itself, named as [names.md](names.md) says, no longer after the tool, from `PreToolUse`, `PostToolUse` and `PostToolUseFailure`, paired by `tool_use_id` when both carry one. The input of a tool is never a step: it may hold a secret. A call that never reports is failed at the end of its batch, its turn or a failed turn, or when Claude Code says it is idle, because it did not run to its end. The calls of subagents are left out, as in live. A prompt after a turn the adapter reported done or failed starts the list again, as the host starts a new turn there; the turn Claude Code starts by itself after a subagent reports keeps the steps. The last fifty calls of a turn are kept.
- **Subagents.** Counted by `agent_id`, from `SubagentStart` to `SubagentStop`, only for a subagent with an `agent_type`. A `Stop` of the session that lists no running subagent and a `StopFailure` forget the ones left.
- **Output.** None. What a tool printed is in the hooks, and the user does not expect it in the notch.

## Consequences

- The chip of the context repeats the title of a Claude Code session, and like the title it is the folder the session started in: it does not follow a later `cd`. A branch, or a path, needs the adapter to read the repository or more of the payload, which is a change of this decision.
- The steps repeat the tool names that live shows, with their times. Claude Code's own todo list would be the plan of its turn, but which hook carries it was not researched, and its items are the agent's words about the user's code.
- The host pairs the moments of steps by their content, so with steps named after tools, a turn of more than fifty calls can give a finished step the time of an earlier call of the same tool.
- Rejected: reading the repository for the branch; the input of a tool as its step; the last message of the agent or what the last tool printed as output.

## The exception: the end of the transcript after `esc`

### Context

Until this change the rule was that the adapter learns about a session from its hooks alone and reads no transcript. Claude Code sends no hook when the user interrupts a turn with `esc`: `Stop` "does not run if the stoppage occurred due to a user interrupt", and no other event fires ([hooks reference](https://code.claude.com/docs/en/hooks), *documented*; [../roadmap/adapter.md](../roadmap/adapter.md), *tested*). A session interrupted that way stayed working in the notch until the `idle_prompt` notification, which comes about sixty seconds after a turn ends and, in a terminal, only when the user seems to be away from it: often never, until the next prompt.

What Claude Code writes instead is one line in the transcript of the session, a message of the user whose content is one text block, `[Request interrupted by user]`, or `[Request interrupted by user for tool use]` when a tool was running or a permission dialog was open. In the runs of 2.1.334 described in [../roadmap/adapter.md](../roadmap/adapter.md), it was written within 60 milliseconds of `esc`, and the lines after it were bookkeeping of Claude Code, never another message. A prompt the user types is written as a message whose content is a string, not a block.

### Decision

The maintainer decided that the adapter may read the end of the transcript of a session, only to look for that mark, and never keep or show what it reads. The limits, chosen for the adapter:

- **Which file.** Only the transcript of the session that sent it: the `transcript_path` of the hooks of that session, accepted only when it is written exactly `~/.claude/projects/<folder>/<session_id>.jsonl`, absolute and normalized, with the home folder of the user, one folder below `projects`, and the `session_id` of the same payload, letters, digits and hyphens only, as its name. Any other path is never opened. A process that posts to the socket cannot make the adapter read another file.
- **How it is opened.** The folder `~/.claude/projects` is resolved at each look, so a `~/.claude` the user keeps as a link still works. Below it, the file is opened with `O_NOFOLLOW_ANY`, which refuses a link anywhere in the path in the same call that opens it, so nothing can be swapped between a check and the opening, and without waiting. It is read only when it is a regular file of the user with no other hard link. A link, a pipe, a folder, a file of another user or a file that has another name elsewhere is not read. A file that does not exist gives nothing.
- **When.** Only while the session is working or waits for the user, at the check the adapter already runs every five seconds for the processes of sessions, and only after a whole check went by without any hook of that session. Sessions are looked at one after the other, and a check does not start while the one before still looks. After a look, the next one reads only when the size of the file changed. A look that gives nothing, the file missing, refused or too slow, is not tried again until the session reports. A session that runs a long tool costs one `fstat` every five seconds; one that reports, or is done, costs nothing.
- **How much.** At most the last 64 KiB, and at most one second per look; a look that takes longer gives nothing.
- **What it looks for.** Among the whole lines of that end, the last one that is a message of the session itself, of `type` `user` or `assistant` and not of a subagent. The turn was interrupted when that message is the user's and its content is one text block that starts with `[Request interrupted by user`. A whole line that does not read as JSON, found before that message, ends the search with no. Nothing else is looked at.
- **What comes out.** Where the line of the mark ends in the file, or nothing, and the size of the file. A mark ends a turn once: found again, while the next prompt of the session waits for other hooks for instance, it changes nothing. The bytes read live in the memory of the adapter for the look and go: they are not kept, logged, sent to Blossom or shown. A failure is not logged either.
- **What a yes does.** What Claude Code saying it is idle does: the session is done, its calls in progress fail, and a request or a question of that session still in the panel is withdrawn. The next prompt starts a new turn with its own steps.

The hooks do not change: their payload already carried `transcript_path`, and installed hooks are not outdated.

### Consequences

- A turn interrupted with `esc` stops working in the notch five to ten seconds after it, instead of a minute later or at the next prompt.
- It shows done, with the toast and the cue of a turn that ends, as after `idle_prompt`: nothing in the hooks says that the user is at the terminal.
- It rests on the transcript, which the documentation of Claude Code calls an internal format. If a later version writes the mark differently, nothing matches and the session waits for `idle_prompt`, as before this change; it does not end a turn by mistake. A user message of the same shape, one text block with those words, would end the turn early; a typed prompt is a string and does not. A mark the adapter never saw, because the next prompt came within five seconds of `esc`, can still end that next turn early when the prompt waits more than five seconds for other hooks of the user; its next hook makes it working again.
- The documentation says the transcript is written asynchronously and may lag. The look comes at least five seconds after the last hook, which covered the 60 milliseconds seen.
- A session whose Claude Code runs with `CLAUDE_CONFIG_DIR` keeps its transcripts elsewhere, so it is never looked at and waits for `idle_prompt`.
- A process of the user can still end a turn early by writing the mark into a transcript, or point `~/.claude` elsewhere. Such a process can already post to the socket and rewrite the settings of Claude Code, see [socket.md](socket.md).
- Rejected: reading at a hook, since none fires after `esc`; ending a turn after a time without hooks, since a long tool is silent too; a watch on the folder of transcripts, which would hold the folder of every session open; reading the whole file, or more of it than the end; keeping anything of what was read.
- To revert: remove the call of `endTurnsTheUserInterrupted` in `adapters/claude/source/main.ts`, the method in the tracker, and `adapters/claude/source/transcript`.
