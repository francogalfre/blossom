import { expect, test } from "bun:test";
import { readServiceEvent } from "../source/service/payload.ts";
import { envelope } from "./events.ts";

function read(type: string, data: object): unknown {
  return readServiceEvent(envelope(type, data));
}

function option(label: string): { value: string; label: string } {
  return { value: label, label };
}

test("each event the adapter reads gives its kind and the identifiers it needs", () => {
  expect(
    read("session.created", {
      sessionID: "child",
      parentID: "parent",
      location: { directory: "/Users/someone/blossom" },
      title: "a title made from the prompt",
    }),
  ).toEqual({
    kind: "created",
    sessionIdentifier: "child",
    parentIdentifier: "parent",
    directory: "/Users/someone/blossom",
  });
  expect(read("session.execution.started", { sessionID: "first" })).toEqual({
    kind: "started",
    sessionIdentifier: "first",
  });
  expect(read("session.execution.succeeded", { sessionID: "first" })).toEqual({
    kind: "succeeded",
    sessionIdentifier: "first",
  });
  expect(read("session.execution.failed", { sessionID: "first", error: {} })).toEqual({
    kind: "failed",
    sessionIdentifier: "first",
  });
  expect(read("session.execution.interrupted", { sessionID: "first", reason: "user" })).toEqual({
    kind: "interrupted",
    sessionIdentifier: "first",
  });
  expect(read("session.deleted", { sessionID: "first" })).toEqual({
    kind: "deleted",
    sessionIdentifier: "first",
  });
  expect(
    read("session.tool.input.started", { sessionID: "first", id: "call", name: "shell" }),
  ).toEqual({
    kind: "toolStarted",
    sessionIdentifier: "first",
    toolIdentifier: "call",
    toolName: "shell",
  });
  expect(read("session.tool.failed", { sessionID: "first", id: "call", error: {} })).toEqual({
    kind: "toolEnded",
    sessionIdentifier: "first",
    toolIdentifier: "call",
    hasSucceeded: false,
  });
  expect(
    read("permission.asked", {
      id: "per_1",
      sessionID: "first",
      action: "shell",
      resources: ["ls", 3, "pwd"],
      metadata: { secret: "kept out" },
    }),
  ).toEqual({
    kind: "permissionAsked",
    sessionIdentifier: "first",
    requestIdentifier: "per_1",
    action: "shell",
    resources: ["ls", "pwd"],
  });
  expect(
    read("permission.replied", { sessionID: "first", requestID: "per_1", reply: "once" }),
  ).toEqual({ kind: "permissionReplied", sessionIdentifier: "first", requestIdentifier: "per_1" });
  expect(read("form.cancelled", { id: "frm_1", sessionID: "first" })).toEqual({
    kind: "formClosed",
    sessionIdentifier: "first",
    formIdentifier: "frm_1",
  });
});

test("a form of one question of one choice is a question, with its description as the text", () => {
  const event = readServiceEvent(
    envelope("form.created", {
      form: {
        id: "frm_1",
        sessionID: "first",
        title: "Questions",
        fields: [
          {
            key: "q0",
            type: "string",
            title: "Database",
            description: "Which database?",
            options: [
              { value: "Postgres", label: "Postgres", description: "a server" },
              { value: "SQLite", label: "SQLite" },
            ],
            custom: true,
          },
        ],
      },
    }),
  );

  expect(event).toEqual({
    kind: "formCreated",
    sessionIdentifier: "first",
    formIdentifier: "frm_1",
    question: {
      key: "q0",
      text: "Which database?",
      options: [
        { value: "Postgres", label: "Postgres" },
        { value: "SQLite", label: "SQLite" },
      ],
    },
  });
});

test("any other form is left to opencode", () => {
  const field = (changes: object) => ({
    key: "q0",
    type: "string",
    description: "Which?",
    options: [option("a"), option("b")],
    ...changes,
  });
  const forms = [
    [field({}), field({ key: "q1" })],
    [field({ type: "multiselect" })],
    [field({ type: "boolean" })],
    [field({ options: [] })],
    [field({ options: ["a", "b", "c", "d", "e"].map(option) })],
    [field({ options: [option("a"), option("a")] })],
    [field({ options: [option("a"), { value: "b", label: " " }] })],
    [field({ options: [option("a"), { value: "x".repeat(129), label: "b" }] })],
    [field({ options: [option("a"), { value: 3, label: "b" }] })],
    [field({ description: " ", title: undefined })],
    [field({ pattern: "^[0-9]+$" })],
    [field({ minLength: 3 })],
    [field({ key: "k".repeat(129) })],
    [],
  ];

  for (const fields of forms) {
    const event = readServiceEvent(
      envelope("form.created", { form: { id: "frm_1", sessionID: "first", title: " ", fields } }),
    );
    expect(event).toMatchObject({ kind: "formCreated", question: undefined });
  }
});

test("what is not an event the adapter reads is nothing", () => {
  const values = [
    null,
    "session.status",
    [],
    { type: "session.status" },
    { type: "session.status", data: "busy" },
    envelope("session.status", { sessionID: "first", status: { type: "sleeping" } }),
    envelope("session.status", { sessionID: "", status: { type: "busy" } }),
    envelope("session.status", { sessionID: 3, status: { type: "busy" } }),
    envelope("session.text.delta", { sessionID: "first", delta: "the answer" }),
    envelope("permission.asked", { id: "per_1", sessionID: "first" }),
    envelope("form.created", { form: { id: "frm_1" } }),
    envelope("server.connected", {}),
    envelope("session.status", { sessionID: "first", status: { type: "busy" } }),
    envelope("session.execution.started", { sessionID: ".." }),
    envelope("session.execution.started", { sessionID: "a/b" }),
    envelope("session.execution.started", { sessionID: "x".repeat(129) }),
    envelope("session.tool.input.started", {
      sessionID: "first",
      id: "call",
      name: "x".repeat(257),
    }),
    envelope("permission.asked", { id: "../per", sessionID: "first", action: "shell" }),
  ];

  for (const value of values) {
    expect(readServiceEvent(value)).toBeUndefined();
  }
});
