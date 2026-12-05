# A plugin uses a token it never sees

**Status:** accepted

## Context

A service that needs an account, such as the GraphQL API of Linear, wants a token in every request. A plugin is code somebody else wrote: if it held the token it could send it anywhere it may reach, or keep it in what it answers. The design was specified in [../roadmap/credentials.md](../roadmap/credentials.md) and confirmed by the maintainer, with sending with a token as a grant of its own.

## Decision

- **The manifest declares, per host, a credential and how it is sent**, from a closed list: `bearer` (`authorization: Bearer <token>`), `token` (`authorization: token <token>`), `authorization` (`authorization: <token>`, the form Linear documents for a personal key) and `api_key` (`x-api-key: <token>`). The host must be one it asks for, never `localhost` or `127.0.0.1`, and has one credential at most. A plugin that declares a credential asks for no host without one, so a token a host echoes, or a new one it answers with, has nowhere else to go. Never in an address or a query.
- **The user types the token in the Plugins pane**, in a secure field that never shows what is kept, next to the host it is sent to and the header it goes in. "Delete" forgets it. The core keeps a token only for a host the plugin declares, and only one word of visible ASCII of 4 096 characters at most, so it cannot add a header line.
- **The Keychain keeps it, reached from Swift.** `CredentialStore` is a port of the application layer; the bridge exposes a UniFFI callback interface, `CredentialKeeper`, that the app implements over the Keychain and hands to the core with `keepCredentialsIn`. One generic password per plugin and host: service `Blossom plugin credential`, `Blossom Development plugin credential` for a Debug build, account `<plugin> <host>`, readable only while the Mac is unlocked, on this device only, never synchronized, in the data protection keychain, and with interaction not allowed, so reading never raises a dialog.
- **The secret never enters the state.** It travels from the field to `keepCredential` of the core, which checks the declaration and the form and writes it through the port; the state, the snapshot, the configuration file, a report, a task and the detail of a failure only know which hosts have one. `Secret` has no `Display`, no `Serialize`, and its `Debug` prints `Secret(…)`.
- **Blossom adds it, after every check.** The host reads the token when a request to that exact host has passed every check of the network, over `https` on port 443, and adds the header to that request only. A plugin may not set `authorization` or `x-api-key` itself, for any host, and may not ask for them, `proxy-authorization`, `www-authenticate` or `authentication-info` among the headers of an answer. No redirect is ever followed.
- **A `GET` carries it; a `POST` only with its own grant.** "Sending with its token" is a switch of its own in the Plugins pane, off until the user turns it on, even with the network, sending and the token granted. The manifest asks for it per host with `sendsWithCredential`, which must name a host it sends to and keeps a credential for. The pane says what it means: the plugin can then do on that host everything the token allows, changing or deleting data included, and reads whatever the host answers.
- **Bound to the plugin and the host.** Removing a plugin deletes its tokens, and so does adding a module over it; a module described without a credential loses it, and its Keychain item is deleted. Saving or deleting a token raises the generation of the plugin and makes its indicator stale.
- **Provisional, the conservative options:** no Touch ID before saving or deleting; no `basic`; when the Keychain cannot be read, a locked Mac included, the request goes without the token and the plugin says what it misses, never a dialog.

## Consequences

- `plugins/linear` reads the issues assigned to the user with a personal key, and says "Needs its token" until it has one and may send it.
- A host the user approved receives the token and may echo it, or answer a request with a new token, in a body the plugin reads. That cannot be stopped, which is why sending with a token is a decision of trust in the plugin, not only in the host.
- A plugin cannot add its own `authorization` header anywhere, which no plugin did before.
- The data protection keychain needs the app signed with a team and an entitlement for a group of the keychain; a build signed ad hoc, as development builds are, cannot keep a token, and the pane says so. A release has both, with a provisioning profile that authorizes the group; see [../roadmap/distribution.md](../roadmap/distribution.md#signing-with-a-developer-id-and-notarizing).
- A module replaced by hand in the folder between two starts keeps the token of the hosts it still declares, as it keeps its grants; adding a module through Blossom deletes them.
- The token crosses the bridge as text when it is typed and when a request needs it.
- Rejected: the C API of Security called from the core, which would make the core depend on a framework of Apple.
- Rejected: one item per host shared by every plugin.
- Rejected: a token in every `POST` to a host the plugin sends to, which turns a token to read into one to write.
