# A plugin reaches only what its manifest asks for and the user granted

**Status:** accepted

## Context

[plugins.md](plugins.md) starts a plugin with nothing: no network, no files, no clipboard, and says each capability is a host function added on purpose. [contributions.md](contributions.md) says the user grants each one, per plugin. A plugin worth installing often needs to read one file or ask one server, and a plugin is code somebody else wrote. Each choice below is the most conservative option. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

A manifest asks for a capability with its scope: the hosts it wants to reach, the paths it wants to read. The user grants or revokes one capability of one plugin at a time. A plugin gets the scope its manifest asks for **and** the user granted, and nothing else.

- **Two capabilities exist: network and files.** Each is one host function, `fetch` and `read`; files later gained `list`, see [listing.md](listing.md). The clipboard is not built: it lives in the platform layer of each app, and nothing asks for it yet.
- **What was not granted is not linked.** A module is linked with the function that does the work only for a capability with a granted scope; otherwise the code that reaches out is not linked, and the same name is linked to a function that can only answer `not_granted`. The check is made when the module is linked, not inside the function that reaches out.
- **A grant is a scope, not a switch.** Granting stores the hosts or the paths the manifest asked for at that moment, in the configuration file. A module that later asks for more keeps what was granted and gets the rest only when the user grants again. A module that later asks for less loses the rest of the grant when it is described, and the configuration file is written without it, so a later module that asks for it again needs a new grant. A module added over a plugin starts with nothing granted.
- **A change takes effect on the next call.** Every question the host is given carries the scope the plugin has then. A grant or a revocation also raises the generation of the plugin and throws away its thread, so the questions still waiting under the old scope are not asked and their answers count for nothing; only the call already running finishes, within its limits. A module linked with another scope is thrown away and linked again first, so it also forgets what it remembered. The indicator of the plugin is stale after either, so peek asks it again the next time it opens, see [asking.md](asking.md).
- **The network is `GET` over `https`, to the hosts by name.** A plugin may also `POST` JSON to a host it declares it sends to, see [sending.md](sending.md). The host of the address has to be one that was granted, exactly: no wildcard, no user in the address, port 443, and no header that changes the host or how the request is framed: `Host`, `Content-Length`, `Transfer-Encoding`, `Connection`, `Upgrade` and their kin. A redirect is returned and not followed. No proxy is used. The addresses a name resolves to must all be public, so a name cannot be pointed at the machine or its network; IPv6 forms that carry an IPv4 address or tunnel to one count as not public. Exactly `localhost` and `127.0.0.1` are the exception when granted: they may use `http` and any port, and must resolve to the machine itself. A body is text of 1 MiB at most.
- **Files are read, never written, under the home folder.** A path is written `~/…` with no `..`. A granted path covers that file, or everything under that folder. Links are followed first, and what they lead to must still be inside what was granted. A link the user put at the granted path, or above it, is followed too: the grant is what the path leads to. Only regular files, as text of 1 MiB at most.
- **A function answers, it does not trap.** `fetch` and `read` answer with the result or with a refusal, `not_granted`, `not_allowed`, `too_large` or `failed`, so a plugin can say something sensible without its permission. A file that does not exist, inside or outside what was granted, gets the same `not_allowed` as a file outside it, so a plugin cannot tell what exists where it may not read.
- **The time of a call covers the function.** A request gets the time the call has left, less a quarter of a second, so a slow server costs the plugin that request and the plugin still answers.
- **The network function is Blossom's own.** The HTTP of Extism is compiled out: it follows redirects, which leads out of the hosts that were granted.

## Consequences

- A plugin that was granted nothing behaves as before this decision: it computes.
- A plugin with both capabilities can send what it reads to the host it was granted. The user grants both knowing the paths and the hosts, which the interface must show next to the switch.
- A plugin cannot reach a service on the local network, whatever its manifest asks: a private address is refused. Only the machine itself can be granted.
- A plugin cannot upload a file or keep a connection open, and posts JSON only to a host it declares, see [sending.md](sending.md).
- An update that asks for one more host needs one more grant. That is the point.
- `ureq` is a new direct dependency of the infrastructure crate, and brings rustls, ring and the bundled roots of `webpki-roots`. Blossom trusts the certificate authorities it ships, not the keychain of the Mac, so a certificate a company installs is not trusted for a plugin.
- Between checking a path and opening it, another process of the user could swap a folder for a link. Such a process can already read the file itself.
- Rejected: one switch per plugin, "allow everything it asks", which grants what a later version adds.
- Rejected: wildcards for hosts, which grant names the user has not seen.
- Rejected: WASI for files, which also hands a module clocks, random numbers and an environment.
- Rejected: writing files and other HTTP methods, until a plugin that needs them exists; `POST` came later, see [sending.md](sending.md).
- Rejected: checking the grant inside one function that is always linked, where one mistake in the check opens everything.
