# Needs you outranks failed, which outranks done

**Status:** accepted

## Context

The ear shows one badge. With several sessions in different states, one state has to win.

## Decision

Priority, lowest first: routine, done, failed, needs you. The badge shows the highest among all sessions and requests.

## Consequences

- An agent waiting on the user is costing time every second, so it wins over one that already failed.
- A failure is never hidden behind a success.
- The order is one enum in the domain. Changing it changes every platform.
