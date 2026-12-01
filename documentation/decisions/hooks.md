# Claude Code sends the folder, its tool calls and its subagents, and no output

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions). It answers decisions 1 and 5 of [../roadmap/detail.md](../roadmap/detail.md) with the option that changes least.

## Context

The protocol carries the context, the steps, the output and the subagents of a session. The Claude Code adapter learns about a session only from its hooks. The specification left two questions: whether the folder is a chip and stays the title, and whether the adapter may read the repository for the branch; and what Claude Code sends as steps and as output.

## Decision

- **Context.** The name of the folder of the session, made visible as the title is, and nothing else. The folder stays the title, so peek, live and the toast keep what they fall back on, and nothing new is shown on a screen someone else can see. The adapter reads no repository and no file: there is no branch.
- **Steps.** One step per call of a tool of the session itself, named after the tool, from `PreToolUse`, `PostToolUse` and `PostToolUseFailure`, paired by `tool_use_id` when both carry one. The input of a tool is never a step: it may hold a secret. A call that never reports is failed at the end of its batch, its turn or a failed turn, or when Claude Code says it is idle, because it did not run to its end. The calls of subagents are left out, as in live. A prompt after a turn the adapter reported done or failed starts the list again, as the host starts a new turn there; the turn Claude Code starts by itself after a subagent reports keeps the steps. The last fifty calls of a turn are kept.
- **Subagents.** Counted by `agent_id`, from `SubagentStart` to `SubagentStop`, only for a subagent with an `agent_type`. A `Stop` of the session that lists no running subagent and a `StopFailure` forget the ones left.
- **Output.** None. What a tool printed is in the hooks, and the user does not expect it in the notch.

## Consequences

- The chip of the context repeats the title of a Claude Code session, and like the title it is the folder the session started in: it does not follow a later `cd`. A branch, or a path, needs the adapter to read the repository or more of the payload, which is a change of this decision.
- The steps repeat the tool names that live shows, with their times. Claude Code's own todo list would be the plan of its turn, but which hook carries it was not researched, and its items are the agent's words about the user's code.
- The host pairs the moments of steps by their content, so with steps named after tools, a turn of more than fifty calls can give a finished step the time of an earlier call of the same tool.
- Rejected: reading the repository for the branch; the input of a tool as its step; the last message of the agent or what the last tool printed as output.
