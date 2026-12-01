# A plugin may post to a host it declares it sends to

**Status:** accepted

## Context

[permissions.md](permissions.md) gave a plugin `GET` and nothing else: a plugin describes, it does not administer. Some services only answer a `POST`, even to read: a GraphQL API, such as the one of Linear, takes its query in the body. Sending is also the way a plugin could carry more of what it read to a host than an address holds.

## Decision

- **Sending is an attribute of a host.** The manifest names, under `network`, the `sends` hosts, each one of its `hosts`: `{ "network": { "hosts": ["api.linear.app"], "sends": ["api.linear.app"] } }`. A manifest that sends to a host it does not ask for, or to `localhost` or `127.0.0.1`, is refused whole: a plugin may read from the machine itself, never drive a service on it. Without `sends` a plugin only reads, so every manifest written before stays as it was.
- **Granted with the network.** Turning on the network grants the hosts and the hosts it sends to that the manifest names then, and turning it off takes both back; a module that comes to send to one more host keeps what was granted until the user grants again, as for hosts.
- **Only `POST`.** No `PUT`, `PATCH` or `DELETE`, and no header that asks a server to read the request as another method: `x-http-method`, `x-http-method-override` and `x-method-override` join the headers a request may never carry. A request carries `post`, `{ "contentType": "application/json", "body": "…" }`; without it, it is a `GET` as before.
- **Bounded and typed.** The body is text of 64 KiB at most, past it `too_large`, and must read as JSON, or it is `not_allowed`; the type is `application/json` and nothing else for now; a request that also sets `content-type` among its headers is `not_allowed`, so the type sent is the one checked.
- **Every rule of a `GET` holds.** The host checks the address, the grant, the port, the user in the address and the headers exactly as before, then that the host is one the plugin may send to; otherwise `not_allowed`, before anything leaves the Mac. No redirect is followed. The request, body included, gets the time left in the call less a quarter of a second.
- **The pane says it.** Under the network switch, each host the plugin sends to reads "Sends data to <host>", and "not granted yet" after it while the switch is on and that host was granted before the module came to send to it.
- **The harness records what was sent.** `Recorded::sent` gives the method, the address, the type and the body of each request that passed the checks, so a test, or a battery that checks plugins, can show that a plugin posts only where it declared it.

## Consequences

- A plugin can query a GraphQL API it was granted.
- A plugin with the network and files could already send what it reads to its hosts in an address; one that sends to a host can put up to 64 KiB of it in a body. The sentence of the pane for a plugin with both stays true, and the line "Sends data to" names where it can.
- A credential goes with a `GET`, and with a `POST` only when the user turned on "Sending with its token" for that host, a grant of its own: with a `POST` a token granted to read would let a plugin act on the account, and some services answer a `POST` with a new token in the body. The body cannot carry the credential, since the plugin never holds it. See [credentials.md](credentials.md).
- Rejected: a permission of its own for sending, separate from the network, which would grant the same hosts twice.
- Rejected: other methods, until a plugin needs to change something.
- Rejected: any content type, which lets a body pass for a form or a file upload.
