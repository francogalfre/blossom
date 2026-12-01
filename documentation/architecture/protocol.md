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

An addition does not change the version. The status `requires_action`, `session/closed`, `$/cancel_request`, the `logo` of an agent, the `reason` of a status and the updates `session_info_update` and `activity_update` were added within version `1`.

## Messages

| Method | Direction | Kind | Origin |
|---|---|---|---|
| `initialize` | host → adapter | request | ACP |
| `session/started` | adapter → host | notification | Blossom |
| `session/update` | adapter → host | notification | ACP |
| `session/closed` | adapter → host | notification | Blossom |
| `session/request_permission` | adapter → host | request | ACP |
| `$/cancel_request` | adapter → host | notification | ACP |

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
          "colors": { "background": "#d97757", "foreground": "#ffffff" },
          "logo": { "catalog": "claude" }
        }
      ]
    }
  }
}
```

One adapter may bring several agents. Colors are `#rrggbb` and identify the agent; they never carry state.

`logo` is optional and has two forms. It carries exactly one of them. What a logo is and which names exist is in [../design/logos.md](../design/logos.md).

| Form | Meaning |
|---|---|
| `{ "catalog": "claude" }` | A logo Blossom ships, by its name: one lowercase word of letters and digits, 32 characters at most. A name the catalog does not have is not an error; the tile shows initials. |
| `{ "path": "M12 2a10 10 0 1 0 0 20z" }` | A logo the adapter sends: path data for a 24 by 24 box, as SVG writes the `d` attribute of a path. |

Path data is checked before it is kept. It must follow the grammar SVG gives path data: begin with a move, hold only the commands of a path (`M`, `L`, `H`, `V`, `C`, `S`, `Q`, `T`, `A`, `Z` and their lowercase forms), each with the numbers it takes, with white space or one comma between two numbers. It must also be 8192 characters long at most and hold no number above 1 000 000 in size. It is one shape in one color, filled with the nonzero rule, the default of SVG: there is no fill, no stroke and no transform to send.

A logo the host cannot use does not cost the agent: the logo is dropped, the agent is announced and its tile shows initials. That covers path data that fails the check, a name that is not one word, a `logo` with both forms at once, and a `logo` in a form the host does not know. Nothing is logged. The message itself must still be JSON the host can read.

The Agent Client Protocol has no logo for an agent. Its second version gives an `Icon` to resource links: a URI to an image, `https:` or `data:`, with a media type and sizes. Blossom does not reuse that shape, because it draws only a shape it was handed and never loads or decodes a file; see [../decisions/logos.md](../decisions/logos.md).

### session/started

In ACP the client creates sessions. Blossom observes sessions that agents start on their own, so the adapter announces them.

```json
{ "jsonrpc": "2.0", "method": "session/started", "params": { "sessionId": "aurora-refactor", "agentId": "aurora" } }
```

### session/update

The ACP notification, with a Blossom variant of `sessionUpdate`.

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

| Status | Meaning |
|---|---|
| `working` | The agent is doing something. |
| `requires_action` | The agent waits for the user and raised no request. ACP gives that state the same name. The session needs you, like one with a pending request. |
| `completed` | The agent finished what it was asked and it is the user's turn: the end of a turn, `end_turn` in ACP. The session is still open. |
| `failed` | The agent stopped on an error. |

A later update replaces the status, whichever it was, also for a session the user dismissed: the notch keeps it and shows it when the session comes back, which `working` and `requires_action` make it do at once. The activity of a dismissed session is not kept; send it after the status that brings the session back. No status ends a session: `session/closed` does.

A status may say why, in the agent's own words:

```json
{ "sessionUpdate": "status_update", "status": "failed", "reason": "The build broke" }
```

`reason` is optional. The host shows it next to a session that waits or failed, and forgets it with the next status. The host also notes the moment each status arrives, with its own clock: that is where the time a session has been working comes from.

The same notification names a session, with the update ACP calls `session_info_update`:

```json
{
  "jsonrpc": "2.0",
  "method": "session/update",
  "params": {
    "sessionId": "aurora-refactor",
    "update": { "sessionUpdate": "session_info_update", "title": "Refactor the reducer" }
  }
}
```

A session says what it is doing with a Blossom variant, `activity_update`:

```json
{
  "sessionUpdate": "activity_update",
  "activity": "Running the tests",
  "progress": { "completed": 118, "total": 240 }
}
```

`activity` is one short line in the agent's own words. The host treats it, like the title and the reason of a session, as a line. White space, line and paragraph separators and control characters separate words, and the words are joined by single spaces. The characters that hide or reorder text are dropped: the soft hyphen, the zero width space, the direction marks, embeddings, overrides and isolates, the invisible operators and the tag characters. The joiners that shape an emoji or a script are kept; the flag of a region, such as the one of Scotland, is drawn without its tags, as a plain black flag. What draws nothing at the start of a line is dropped before the line is cut. A line longer than 240 Unicode scalar values is cut to at most 239, without the spaces, fillers and joiners at the end of the cut, and ends in an ellipsis. A line with nothing to draw, only spaces, fillers such as the braille blank, joiners, variation selectors or characters the system ignores, counts as blank, also when it is long enough to be cut. The codes of a terminal, such as the ones that color text, are not understood: their escape character separates words like any control character, so `build\u{1b}[31mfailed` reads `build [31mfailed`. `progress` is optional and only for a step that can be counted: two unsigned integers, a `total` above zero and a `completed` that does not pass it. A progress of two unsigned integers that do not make sense together, a total of zero or a completed above the total, is ignored and the activity stays. A progress that is not two unsigned integers of 64 bits, a negative number, a fraction, a string, a missing member or a number above that range, makes the message invalid, and the host drops the whole message like any other invalid one: the activity before it stays on screen. A later update replaces both, and an update whose activity is blank withdraws them, for an agent that is thinking again. A status that differs from the one before forgets them too; repeating the same status does not, so send the status first and the activity after it. Live shows them for the one working session, and peek shows the progress of a working row.

The title is what a list of sessions shows. A later one replaces it, and a session that never sends one is listed as untitled. An update without a title changes nothing.

### session/closed

The counterpart of `session/started`: the user ended the session in the agent's own interface. ACP has `session/close`, a request the client sends. Here the adapter reports it, so only the word is shared.

```json
{ "jsonrpc": "2.0", "method": "session/closed", "params": { "sessionId": "aurora-refactor" } }
```

The host removes the session at once, with nothing left for the user to dismiss, and answers `cancelled` to each of its requests that was still pending. A session the host does not know is ignored. The message carries no reason: the host does the same whatever the reason.

### session/request_permission

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "session/request_permission",
  "params": {
    "sessionId": "borealis-tests",
    "toolCall": { "toolCallId": "borealis-tests-run", "title": "bun run test --filter notch" },
    "options": [
      { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
      { "optionId": "reject", "name": "Reject", "kind": "reject_once" }
    ]
  }
}
```

`toolCall.title` is the one text the request panel shows, in a code block. So `title` says what the agent wants to do, in the agent's own words, with the command or the path in it: `rm -rf build`, not `Run a command`. ACP agents write it the same way. There is no separate field for the command or the path. It is what the user approves, so the host shows it whole, line breaks included, and writes the characters that hide or reorder text as their escapes, `\u{202e}` for a right-to-left override, so no control character reorders what is shown. Letters of a right-to-left script still order themselves and the digits and punctuation next to them as such scripts do. Nothing else is escaped: blank lines, fillers, joiners and a literal backslash are shown as they are, and the block scrolls, so a long title can still keep part of a command below the fold. Write the command first. The names of the options and the name of an agent are not treated yet.

The host keeps the request pending until the user resolves it with one of the options it offered. Then it answers the adapter that asked, with the `id` of the request and the chosen option:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "selected", "optionId": "allow" } } }
```

The host gives every request an identifier of its own and matches the answer to the adapter and the `id` the request arrived with. `toolCallId` only has to mean something to the adapter: two pending requests may carry the same one.

A request that stops being pending without the user resolving it gets the other outcome ACP defines, which an adapter must accept:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "cancelled" } } }
```

The host sends it in three cases:

- The request names a session the host does not know: one the adapter never announced or one it closed. The host answers at once and the request is never pending. A session the user dismissed is known: its request brings it back to the notch.
- The adapter closes the session with `session/closed` while the request is pending.
- The adapter cancels the request with `$/cancel_request`.

So a request the host could read gets exactly one response for as long as its adapter is there to read it. A request the host cannot read is skipped like any other message it does not know. When the standard output of the adapter ends, or when the host drops the adapter, the host drops the requests of that adapter that were still pending and sends nothing.

### $/cancel_request

The ACP notification that cancels a request, sent by the side that sent the request. An adapter sends it to withdraw a permission request the user answered somewhere else, such as the agent's own terminal. `requestId` is the `id` of that `session/request_permission`.

```json
{ "jsonrpc": "2.0", "method": "$/cancel_request", "params": { "requestId": 1 } }
```

The request stops being pending and, as ACP requires, still gets its response, with the `cancelled` outcome:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "cancelled" } } }
```

A `requestId` that names no pending request of that adapter is ignored: one the host never saw, one it already answered, or one another adapter sent. So when a cancellation crosses the answer of the user, the adapter gets that answer and nothing else.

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

| Method of `host` | Sends |
|---|---|
| `startSession(session)` | `session/started` |
| `updateSession(sessionId, status, reason)` | `session/update` with `status_update`. `reason` is optional |
| `nameSession(sessionId, title)` | `session/update` with `session_info_update` |
| `reportActivity(sessionId, activity, progress)` | `session/update` with `activity_update`. `progress` is optional |
| `closeSession(sessionId)` | `session/closed` |
| `requestPermission(request, withdrawal)` | `session/request_permission`. The promise resolves with the outcome the host answers. |

`withdrawal` is an optional `AbortSignal`. When it aborts, the SDK sends `$/cancel_request` for that request. The promise still resolves with the answer of the host, normally `cancelled`.

`adapters/mock` is a complete example.

The SDK types in `sdks/adapter/source/protocol/` are written by hand. A change to a message in `crates/protocol` changes them in the same commit. Generating them from the JSON Schema becomes worth its dependency once the protocol outgrows a handful of messages.
