import type { ServiceEvent } from "../source/service/event.ts";
import { readServiceEvent } from "../source/service/payload.ts";

let nextEvent = 1;

export function envelope(type: string, data: object, directory = "/Users/someone/blossom"): object {
  const identifier = `evt_${nextEvent}`;
  nextEvent += 1;
  return { id: identifier, created: Date.now(), type, location: { directory }, data };
}

export function eventOf(value: object): ServiceEvent {
  const event = readServiceEvent(value);
  if (event === undefined) {
    throw new Error("the value is not an event the adapter reads");
  }
  return event;
}

export function created(sessionIdentifier: string, parentIdentifier?: string): ServiceEvent {
  return eventOf(
    envelope("session.created", {
      sessionID: sessionIdentifier,
      parentID: parentIdentifier,
      projectID: "project",
      location: { directory: "/Users/someone/blossom" },
      slug: "slug",
      title: "a title made from the prompt",
      version: "2.4.3",
    }),
  );
}

export function execution(
  sessionIdentifier: string,
  stage: "started" | "succeeded" | "failed" | "interrupted",
): ServiceEvent {
  const data =
    stage === "failed"
      ? { sessionID: sessionIdentifier, error: { type: "unknown", message: "it broke" } }
      : stage === "interrupted"
        ? { sessionID: sessionIdentifier, reason: "user" }
        : { sessionID: sessionIdentifier };
  return eventOf(envelope(`session.execution.${stage}`, data));
}

export function toolStarted(
  sessionIdentifier: string,
  identifier: string,
  name: string,
): ServiceEvent {
  return eventOf(
    envelope("session.tool.input.started", {
      sessionID: sessionIdentifier,
      assistantMessageID: "msg_1",
      id: identifier,
      name,
    }),
  );
}

export function toolEnded(
  sessionIdentifier: string,
  identifier: string,
  hasSucceeded = true,
): ServiceEvent {
  return eventOf(
    envelope(hasSucceeded ? "session.tool.success" : "session.tool.failed", {
      sessionID: sessionIdentifier,
      assistantMessageID: "msg_1",
      id: identifier,
      content: [{ type: "text", text: "what the tool printed" }],
      executed: true,
    }),
  );
}

export function permissionAsked(
  sessionIdentifier: string,
  requestIdentifier: string,
  resources: string[] = ["git push origin main"],
): ServiceEvent {
  return eventOf(
    envelope("permission.asked", {
      id: requestIdentifier,
      sessionID: sessionIdentifier,
      action: "shell",
      resources,
    }),
  );
}

export function questionForm(
  sessionIdentifier: string,
  formIdentifier: string,
  fields: object[] = [
    {
      key: "q0",
      type: "string",
      title: "Database",
      description: "Which database should I use?",
      options: [
        { value: "Postgres", label: "Postgres" },
        { value: "SQLite", label: "SQLite" },
      ],
      custom: true,
    },
  ],
): ServiceEvent {
  return eventOf(
    envelope("form.created", {
      form: { id: formIdentifier, sessionID: sessionIdentifier, title: "Questions", fields },
    }),
  );
}
