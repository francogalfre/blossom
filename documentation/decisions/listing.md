# A plugin granted a folder can list it

**Status:** accepted

## Context

[permissions.md](permissions.md) gives a plugin granted files one function, `read`, which reads one text file at a path it already knows. A plugin that counts something in a folder, or reads the logs an agent writes under names it cannot guess, needs to know what a folder holds. A plugin has no clock either, so it cannot tell which of many logs are recent without reading them all, and one call has two seconds. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

The files capability gains a second host function, `list`, linked exactly as `read` is: with the granted scope, or as a function that only answers `not_granted`.

- **It takes what `read` takes**, `{ "path": "~/…" }`, and checks the path the same way: written `~/` with no `..`, inside a granted path as written, and still inside what that path leads to once links are followed. A folder outside it and one that does not exist are refused the same, `not_allowed`; a path that is not a folder is `failed`.
- **It answers with the entries of that folder, one level**, sorted by name: the `name`, the `kind`, `file`, `folder` or `other`, the `size` in bytes of a file, and `modifiedSeconds`, when it was last changed in seconds since 1970. A link is `other` and is not followed, so listing says nothing about where it leads; reading through it still follows the rule of `read`. A name that is not UTF-8 is left out.
- **A folder of more than 4 096 entries is `too_large`**, so one answer stays small.
- **No new permission.** Listing is part of files: a plugin granted a folder could already learn, one `read` at a time, which names exist in it.
- **A plugin chooses a folder by asking for a fixed path.** The manifest still names the paths; the user who wants a plugin to look at another folder puts a link at the path it asks for, which [permissions.md](permissions.md) already follows. Superseded for folders by [folders.md](folders.md): the user now chooses the folder in settings.

## Consequences

- A plugin can walk a folder it was granted and read only the files it needs, within its call.
- The time a file changed tells a plugin roughly when the user last worked, which it could not learn before. It is the time of a file inside what the user granted.
- A plugin built with a newer SDK that imports `list` does not load in an older Blossom, which does not link it. The manifest does not change.
- Rejected: following links when listing, which would tell a plugin the size and time of a file outside what was granted.
- Rejected: a recursive listing, which has no bound on its size.
- Rejected: a folder the user picks with a panel of the system, which is a change of the manifest, the configuration and the Plugins pane; it is specified in [../roadmap/plugins.md](../roadmap/plugins.md).
