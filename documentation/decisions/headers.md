# A plugin names the headers of an answer it wants back

**Status:** accepted

## Context

An answer of `fetch`, in [permissions.md](permissions.md), was a status and a body. A service often says in a header what a plugin needs to behave well, such as how many requests it has left before it refuses them: `plugins/releases` could only stop at the first refusal of GitHub. Headers can also carry what a plugin should not have: a cookie that identifies the user, or text built to look like something else once drawn. The specification is "The headers of an answer" in [../roadmap/plugins.md](../roadmap/plugins.md).

## Decision

- **The plugin names them.** A request may carry `answerHeaders`, the names of the headers it wants, 16 at most, each of lowercase letters, digits and hyphens and 64 characters at most. The answer carries in `headers` those of them the server sent, and no other. A request that names none is answered as before.
- **Never `set-cookie`**, nor the older `set-cookie2`. Asking for either, for more than 16 names or for a name of another form is `not_allowed`, so the author learns the mistake instead of reading nothing.
- **A value is plain or left out.** One line of visible ASCII and spaces, 256 characters at most; any other value is left out, never cut. Of a header sent several times the first value is kept.
- **The checks are the host's**, after the same checks of the address and the grant as before, so they hold for the internet and for the recorded network of the harness alike.
- **An older Blossom ignores the key** and answers without `headers`, which the SDK reads as empty, so the contract keeps its version.

## Consequences

- A plugin can respect the limits of a service before it hits them: `plugins/releases` sends nothing while GitHub says none is left and the clock is before the reset.
- A header names what a server chose to tell, such as its software or a request identifier; a plugin granted that host could already read the same in a body the server writes.
- Rejected: every header of the answer, which hands a plugin cookies and whatever else a server sends.
- Rejected: a fixed list of headers chosen by Blossom, which a new service would wait on.
- Rejected: cutting a value that is too long, which can turn a number into another.
