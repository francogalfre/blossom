# Done means it is the user's turn

**Status:** accepted

## Context

Agents that work in turns never "finish": each answer ends a turn and the session stays open. Blossom needed one meaning for the green badge.

## Decision

A session is done when the agent finished what it was asked and waits for the user. For a turn-based agent that is the end of every turn; a new prompt makes it working again. A session that stops to ask anything needs you. A session closed in the agent's own interface leaves the ear at once. A subagent is never a session: it belongs to the session that started it.

## Consequences

- Green always means "your turn", for every kind of agent.
- A dismissed session returns when it works again, when it waits for the user, or when it raises a request, as long as it is one of the hundred dismissed last.
- Three subagents of one task are one thing to watch, not three.
- The protocol must tell a finished turn from a finished session.
