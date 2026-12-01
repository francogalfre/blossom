# Credentials a plugin never sees

Built, as [../decisions/credentials.md](../decisions/credentials.md) records, with what the maintainer decided below. Part of phase 9, [plugins.md](plugins.md). This page keeps the specification and the threats it was built against.

## What the maintainer decided

- Built as specified: the Keychain reached from Swift through a UniFFI callback port, `Secret` that cannot be printed or serialized, one item per plugin and host, a closed list of kinds, never in an address, a snapshot, a log, an error or the detail of a failure, trimmed like the grants when a module is described, and deleted with the plugin.
- A token in a `POST` is a grant of its own. The manifest asks for it per host with `sendsWithCredential`, a host it asks for, sends to and keeps a credential for; the pane has a switch of its own, off until the user turns it on, which says that the plugin can then do on that host everything the token allows, changing or deleting data included, and that a read-only token is the one to use. Without it a token goes only with a `GET`.
- The three open questions take the conservative option: no Touch ID; no `basic`; with the Mac locked or the Keychain out of reach the request goes without the token and the plugin says so, never with a dialog.
- Built after the specification: a fourth kind, `authorization`, the token as it is, which Linear documents for its personal keys; and a plugin may not set `authorization` or `x-api-key` for any host, not only for one with a credential, so it cannot learn whether one is kept.

## Goal

A plugin can reach a service that needs an account, such as the API of GitHub with a token, without ever holding the token. The user types it once in settings, macOS keeps it in the Keychain, and Blossom adds it to the requests of that plugin to the one host the user approved.

## Scope

- A manifest declares, per host it asks for, that it needs a credential and how it is sent, from a closed list.
- The Plugins pane has a secure field per credential, says to which host exactly it is sent, and can delete it.
- The core keeps no secret in its state, its snapshot, the configuration file, a log, an error or the detail of a failure.
- The host adds the credential only to a request over `https` on port 443 to that exact host: a `GET`, or a `POST` when the user also turned on sending with it, see What the maintainer decided.
- A sample plugin with a credential, tested with a recorded server in the harness.

## Out of scope

- A credential in an address, a query or a body. OAuth flows, refreshing a token, several accounts per host.
- Reading the Keychain items of other apps.
- Credentials for `localhost` or `127.0.0.1`, which are plain `http`.

## Decisions taken

These follow the most conservative option and are the maintainer's to change.

| Decided | Discarded | Why |
|---|---|---|
| The Keychain is reached from Swift. `CredentialStore` is a port in `crates/application/src/ports`, with `read(plugin, host)`, `write(plugin, host, secret)` and `delete(plugin, host)`; the bridge exposes it as a UniFFI callback interface that the app implements with `SecItemAdd`, `SecItemCopyMatching` and `SecItemDelete`, and hands to `Core::start`. The tests pass a store in memory. | The C API of Security called from `crates/infrastructure`, through a crate such as `security-framework`. | The core depends on no framework of Apple, see [../decisions/core.md](../decisions/core.md); a port keeps another platform free to keep secrets its own way. The secret crosses the bridge only when the host needs it for a request and when the user types it. |
| A secret is a type of its own, `Secret`, in the application layer: no `Display`, no `Serialize`, a `Debug` that prints `Secret(…)`, and it is never part of `NotchState`, `PluginSettings`, a report or a task. The snapshot carries, per declared credential, only whether one is kept. | A string. | Every place a value can leak, a `{:?}` in a test, a failure detail, the configuration file, becomes a compile error or prints nothing. |
| A Keychain item per plugin and host: service `Blossom plugin credential`, account `<plugin identifier> <host>`, `kSecAttrAccessibleWhenUnlockedThisDeviceOnly`, not synchronized. | One item per host shared by every plugin; an item that iCloud carries to other Macs. | Two plugins that ask for the same host each have their own, and neither can use the other's. |
| The manifest asks with `{ "network": { "hosts": ["api.github.com"], "credentials": [{ "host": "api.github.com", "kind": "bearer" }] } }`. `kind` is one of `bearer`, sent as `authorization: Bearer <secret>`, `token`, sent as `authorization: token <secret>`, and `api_key`, sent as `x-api-key: <secret>`. The host must be one of the `hosts` it asks for, and neither `localhost` nor `127.0.0.1`; at most one credential per host. | Any header name; a template the plugin writes. | A closed list cannot be turned into a header that changes the request, and the pane can say exactly what is sent. |
| The host adds the header after every check of the address and the grant, only when the address is `https` on port 443, its host is exactly the credential's, the network for that host is granted, and a secret is kept for that plugin and that host. A request of the plugin that sets that header itself is `not_allowed`, so a plugin cannot learn by elimination whether a secret is kept. | Adding it to any request to a granted host; letting the plugin set it. | A redirect is already returned and never followed, `max_redirects(0)` in `crates/infrastructure/src/plugin/internet.rs`, so the secret never reaches a second host; that stays true and gets a test with a credential. |
| `answerHeaders` may never name `authorization`, `proxy-authorization`, `www-authenticate`, `authentication-info` or `x-api-key`. | Filtering them out of the answer silently. | A server that echoes what it received in a header would hand the secret back; asking for it is refused as `not_allowed`, like `set-cookie`. |
| Removing a plugin deletes its credentials. Adding a module over it deletes them, as it starts its grants again. A module described with fewer credentials loses those it no longer declares, as grants shrink. Revoking the network of a host keeps the secret but stops sending it. | Keeping credentials across a replacement. | A credential is bound to the module the user approved and to the host. |
| The pane shows, under the network switch, one row per credential: "Token for api.github.com", "Sent only to api.github.com as Authorization: Bearer", a secure field that never shows what is kept, "Save" and, once one is kept, "Delete". The field is empty after saving. | Showing the last characters of the token. | The pane must say exactly where the secret goes, which is the promise. |
| The sentence under a plugin with the network and files becomes: "With both, <name> can send what it reads to these hosts. A token is sent only to its host and the plugin never reads it." | | The warning the pane already gives stays true. |

## Tasks

1. **Contract.** Layers: protocol, plugin SDK. `credentials` under `network` in `NetworkPermission`, the JSON Schema, and `CredentialKind`. Done when: a manifest with a credential for a host it does not ask for, for `localhost`, with an unknown kind or two for one host is refused whole, in tests of `translation.rs`.
2. **Port and secret.** Layers: application. `Secret`, the port `CredentialStore`, the intents `saveCredential { plugin, host, secret }` and `deleteCredential { plugin, host }`, the description of what a plugin declares, and `hasCredential` in what the registry projects. Saving and deleting raise the generation and make the indicator stale. Done when: reducer tests show that the state never holds a secret, and that removing or replacing a plugin asks the store to delete.
3. **Host.** Layers: infrastructure. The host takes the store as a value next to the network and the clock; `network::get` adds the header as above and refuses a request that sets it. `Internet` keeps refusing redirects. Done when: tests through the host, with a store in memory and the server of the tests, show the header arriving only at the exact host, never over `http`, never after a revocation, never on a redirect to another host or to another path that the plugin then fetches without a grant, and never in the answer, the failure or the detail of a failure.
4. **Bridge and Keychain.** Layers: bridge, platform. The callback interface, its Swift implementation over the Keychain in `apps/macos/sources/platform`, and the intents. No test writes to the Keychain of the user: the tests of the bridge pass a store in memory, and the Keychain implementation is tried by hand with an item of its own service, then deleted.
5. **Pane.** Layers: presentation. The rows above, reachable by keyboard and labeled for VoiceOver, every word through the String Catalog.
6. **Sample.** Layers: plugins, harness. `plugins/releases` declares a `bearer` credential for `api.github.com`, optional: with one, GitHub allows 5 000 requests an hour. The harness gains a store in memory, and `Recorded` records the headers of each request, so its test shows that the header arrives and that nothing the plugin answers carries it.
7. **Documentation.** The guide, [../architecture/plugins.md](../architecture/plugins.md), the glossary and a decision in [../decisions/](../decisions/README.md).

## Threats to review

- **A plugin that declares a credential for a host that is not what its name says.** The pane names the host in every row, and the host is one of those the user grants by name; nothing else is possible.
- **Two plugins that ask for the same host.** Each has its own item and its own field; one never sends or reads the other's.
- **A module that changes on disk and comes to ask for another host.** The credential is bound to the plugin and the host; a host it no longer declares loses its credential when it is described, and a new host has none until the user types one.
- **A server that reflects the header in its body.** It cannot be stopped. The credential only goes to the host the user approved, which already holds it; the plugin can read what that host writes back. The pane says the token is sent to that host, and the guide says to ask only for a credential the plugin needs.
- **A plugin that builds an address to the right host that makes the service act**, such as a `GET` that a badly designed API treats as a change. Only `GET` exists; the scope of the token is the user's to choose, and the pane should say "Use a token with the least access it needs".
- **A plugin that sends to a host with a credential.** A `POST` never carries the credential. With one, a token granted to read would let the plugin act on the account, such as a GraphQL mutation, and a service can answer a `POST` with a new token in its body, which the plugin would then read. The body the plugin builds cannot carry the credential itself, since the plugin never holds it. A credential for writing would be a decision of its own, with its own line in the pane, such as "Can act on your account at <host>".
- **Timing.** A request with a credential may take longer; with whole seconds for a clock and `now` frozen in a call, a plugin cannot time it.
- **`localhost`.** Refused in the manifest: plain `http` would send the secret in the clear.
- **Memory.** The secret lives in the host only for the request, in a `Secret` that is dropped after it; zeroing it on drop is left open, since the HTTP stack copies the header.

## Open questions

| Question | Why it matters |
|---|---|
| Should Blossom ask for Touch ID or the password of the Mac before saving or deleting a credential? | It would stop another app of the user that drives the interface; it adds a dialog each time. |
| Should the list of kinds include `basic`? | Some services want a user and a password; it is two secrets in one header. |
| Should a kept credential be readable by Blossom while the Mac is locked, for a plugin asked while the screen is locked? | `WhenUnlockedThisDeviceOnly` refuses it, and the plugin then reads without the token. |
