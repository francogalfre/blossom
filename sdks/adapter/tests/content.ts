import { describe, expect, test } from "bun:test";
import { Connection } from "../source/connection.ts";
import type { Message } from "../source/protocol/message.ts";
import type { PermissionRequest } from "../source/protocol/permission.ts";
import type { QuestionsRequest } from "../source/protocol/question.ts";
import type { StdioTransport } from "../source/transport/stdio.ts";

class MessageTransport implements Pick<StdioTransport, "send" | "listen"> {
  readonly messages: Message[] = [];

  send(message: Message): void {
    this.messages.push(message);
  }

  listen(): Promise<void> {
    return Promise.resolve();
  }
}

const hostCharacters = 65_536;
const hostLines = 2000;

function permission(newText: string): PermissionRequest {
  return {
    sessionId: "first",
    toolCall: {
      toolCallId: "write",
      title: "Write main.rs",
      kind: "edit",
      content: [
        { type: "diff", path: "/Users/you/blossom/main.rs", oldText: null, newText },
        { type: "content", content: { type: "text", text: "after the limit" } },
      ],
    },
    options: [{ optionId: "reject", name: "Reject", kind: "reject_once", takesNote: true }],
  };
}

describe("a place", () => {
  test("is sent as the terminal of a session, alone in its update", () => {
    const transport = new MessageTransport();
    const connection = new Connection(transport);

    connection.placeSession("first", {
      device: "/dev/ttys004",
      bundleIdentifier: "com.apple.Terminal",
    });

    expect(transport.messages[0]?.params).toEqual({
      sessionId: "first",
      update: {
        sessionUpdate: "session_info_update",
        terminal: { device: "/dev/ttys004", bundleIdentifier: "com.apple.Terminal" },
      },
    });
  });
});

describe("what a permission would do", () => {
  test("travels as it is while it fits", () => {
    const transport = new MessageTransport();
    void new Connection(transport).requestPermission(permission("fn main() {}"));

    expect(transport.messages[0]?.params).toEqual(permission("fn main() {}"));
  });

  test("past the limits of the host keeps just enough for the host to say it was cut", () => {
    const transport = new MessageTransport();
    void new Connection(transport).requestPermission(permission("é".repeat(200_000)));

    const sent = transport.messages[0]?.params as PermissionRequest;
    const content = sent.toolCall.content ?? [];
    expect(content).toHaveLength(1);
    const [change] = content;
    expect(change?.type === "diff" ? Array.from(change.newText).length : 0).toBe(
      hostCharacters + hostLines + 1,
    );
  });

  test("resolves with the note the host sends with an option", async () => {
    const connection = new Connection(new MessageTransport());

    const outcome = connection.requestPermission(permission("fn main() {}"));
    connection.resolve(1, {
      outcome: { outcome: "selected", optionId: "reject", note: "Keep it in Rust" },
    });

    expect(await outcome).toEqual({
      outcome: "selected",
      optionId: "reject",
      note: "Keep it in Rust",
    });
  });
});

describe("questions", () => {
  const questions: QuestionsRequest = {
    sessionId: "first",
    message: "Two things",
    questions: [
      {
        question: "Which database?",
        options: [
          { optionId: "1", name: "Postgres" },
          { optionId: "2", name: "SQLite" },
        ],
        takesText: true,
      },
      { question: "Which table?", options: [] },
    ],
  };

  test("are asked as one form with a property for each, in order", () => {
    const transport = new MessageTransport();

    void new Connection(transport).askQuestions(questions);

    expect(transport.messages[0]?.params).toEqual({
      sessionId: "first",
      mode: "form",
      message: "Two things",
      requestedSchema: {
        type: "object",
        properties: {
          answer1: {
            type: "string",
            title: "Which database?",
            oneOf: [
              { const: "1", title: "Postgres" },
              { const: "2", title: "SQLite" },
            ],
            takesText: true,
          },
          answer2: { type: "string", title: "Which table?" },
        },
        required: ["answer1", "answer2"],
      },
    });
  });

  test("one question is asked with its text as the message, under the usual property", () => {
    const transport = new MessageTransport();
    const [first] = questions.questions;
    if (first === undefined) {
      throw new Error("there is no question");
    }

    void new Connection(transport).askQuestions({ ...questions, questions: [first] });

    const sent = transport.messages[0]?.params as { message: string; requestedSchema: unknown };
    expect(sent.message).toBe("Which database?");
    expect(sent.requestedSchema).toMatchObject({ required: ["answer"] });
  });

  test("resolve with an option or a text for each, and cancelled for anything else", async () => {
    const connection = new Connection(new MessageTransport());

    const answered = connection.askQuestions(questions);
    const typed = connection.askQuestions(questions);
    const missing = connection.askQuestions(questions);
    const cancelled = connection.askQuestions(questions);
    connection.resolve(1, { action: "accept", content: { answer1: "2", answer2: "users" } });
    connection.resolve(2, { action: "accept", content: { answer1: "Neither", answer2: "users" } });
    connection.resolve(3, { action: "accept", content: { answer1: "2" } });
    connection.resolve(4, { action: "cancel" });

    expect(await answered).toEqual({
      outcome: "answered",
      answers: [{ optionId: "2" }, { text: "users" }],
    });
    expect(await typed).toEqual({
      outcome: "answered",
      answers: [{ text: "Neither" }, { text: "users" }],
    });
    expect(await missing).toEqual({ outcome: "cancelled" });
    expect(await cancelled).toEqual({ outcome: "cancelled" });
  });
});
