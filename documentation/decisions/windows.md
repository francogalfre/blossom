# A plugin reads a large file one window at a time

**Status:** accepted

## Context

[permissions.md](permissions.md) lets `read` return a file of 1 MiB at most, and refuses a larger one as `too_large`. The logs an agent writes grow far past that in a day, and what a plugin wants of them is usually the end. One call has two seconds and a memory of 16 MiB, so reading a whole large file into a plugin is not an option either. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

`read` takes an optional `from`, a byte of the file. Without it, `read` is what it was. With it, the host reads at most 1 MiB of the file from that byte, whatever the size of the file, and answers with the whole characters in it: it leaves out the bytes at the start, three at most, that end a character begun before `from`, and a character a full window cuts at its end. A window that starts past the end is empty. Any other byte that is not UTF-8, an unfinished character at the end of the file among them, fails the read, as it fails a whole file.

The path is checked exactly as for a whole file. Nothing else changes: no new function, no new permission.

## Consequences

- A plugin can read the end of a large log, or walk it back from the end, inside its call.
- A plugin that joins two windows loses at most the one character the edge cut; a line that holds only ASCII where the edge falls is joined whole.
- A plugin learns the size of a file from `list`, and can read any part of a file it was granted. It could already read all of a file under 1 MiB.
- Rejected: a larger limit for one read, which costs the memory of the plugin.
- Rejected: answering with where the window starts and ends, one more shape to read, which a plugin that walks a log back from its end does not need.
