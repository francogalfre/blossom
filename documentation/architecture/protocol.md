# Adapter protocol

An adapter is a process Blossom launches. Both sides exchange JSON-RPC 2.0 messages over stdio.

Names and shapes follow the [Agent Client Protocol](https://agentclientprotocol.com) where they overlap. Blossom takes the role ACP calls the client and the adapter the role of the agent.

## Transport

- One message per line, UTF-8, no embedded newlines.
- Standard output carries protocol messages only. Adapters log to standard error.
- Object keys are `camelCase`; discriminator values are `snake_case`.
- Request identifiers are unsigned integers.
- The host skips messages it does not know, so adapters that use later additions keep working.
- When the host closes standard input, the adapter exits.

## Version

`protocolVersion` is a single integer that only changes on breaking changes. The current version is `1`.

The host sends the latest version it supports. The adapter answers with the same version if it supports it, otherwise with the latest it does. On a mismatch the host closes the connection.

## Messages

| Method | Direction | Kind | Origin |
|---|---|---|---|
| `initialize` | host → adapter | request | ACP |
| `session/started` | adapter → host | notification | Blossom |
| `session/update` | adapter → host | notification | ACP |
| `session/request_permission` | adapter → host | request | ACP |

### initialize

```json
{ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": 1 } }
```

```json
{
  "jsonrpc": "2.0",
  "id": 0,
  "result": {
    "protocolVersion": 1,
    "manifest": {
      "displayName": "Mock",
      "agents": [
        {
          "agentId": "aurora",
          "displayName": "Aurora Code",
          "colors": { "background": "#d97757", "foreground": "#ffffff" }
        }
      ]
    }
  }
}
```

One adapter may bring several agents. Colors are `#rrggbb` and identify the agent; they never carry state.

### session/started

In ACP the client creates sessions. Blossom observes sessions that agents start on their own, so the adapter announces them.

```json
{ "jsonrpc": "2.0", "method": "session/started", "params": { "sessionId": "aurora-refactor", "agentId": "aurora" } }
```

### session/update

The ACP notification, with a Blossom variant of `sessionUpdate`. Status is `working`, `completed` or `failed`.

```json
{
  "jsonrpc": "2.0",
  "method": "session/update",
  "params": {
    "sessionId": "aurora-refactor",
    "update": { "sessionUpdate": "status_update", "status": "completed" }
  }
}
```

### session/request_permission

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "session/request_permission",
  "params": {
    "sessionId": "borealis-tests",
    "toolCall": { "toolCallId": "borealis-tests-run", "title": "Run the test suite" },
    "options": [
      { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
      { "optionId": "reject", "name": "Reject", "kind": "reject_once" }
    ]
  }
}
```

The host keeps the request pending until the user resolves it with one of the options it offered. Then it answers the adapter that asked, with the `id` of the request and the chosen option:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "selected", "optionId": "allow" } } }
```

The host gives every request an identifier of its own and matches the answer to the adapter and the `id` the request arrived with. `toolCallId` only has to mean something to the adapter: two pending requests may carry the same one.

A request that stops being pending without the user resolving it gets the other outcome ACP defines, which an adapter must accept:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "cancelled" } } }
```

The host sends it in two cases:

- The request names a session the host does not know: one the adapter never announced, or one the user already dismissed. The host answers at once and the request is never pending.
- The user dismisses the session while the request is pending.

So a request the host could read gets exactly one response for as long as its adapter is there to read it. A request the host cannot read is skipped like any other message it does not know. When the standard output of the adapter ends, or when the host drops the adapter, the host drops the requests of that adapter that were still pending and sends nothing.

## JSON Schema

`bun run generate` writes the schema of every message to `crates/protocol/generated/schema.json`. Use it to write an adapter in a language without an SDK.

## TypeScript SDK

```ts
import { serve } from "@blossom/adapter";

await serve(manifest, (host) => {
  host.startSession({ sessionId: "first", agentId: "aurora" });
  host.updateSession("first", "completed");
});
```

`adapters/mock` is a complete example.

The SDK types in `sdks/adapter/source/protocol/` are written by hand. A change to a message in `crates/protocol` changes them in the same commit. Generating them from the JSON Schema becomes worth its dependency once the protocol outgrows a handful of messages.
