import { isRecord } from "@blossom/adapter";
import type { QuestionOfAForm, ServiceEvent } from "./event.ts";

const mostOptionsOfAQuestion = 4;
const longestOptionValue = 128;
const longestLabel = 1024;
const longestQuestion = 4096;
const longestToolName = 256;
const longestDirectory = 4096;
const identifierOfTheService = /^[0-9A-Za-z_-][0-9A-Za-z._-]{0,127}$/;
const constraintsAnOptionMayNotMeet = ["format", "minLength", "maxLength", "pattern"];

export const typesOfTheEventsRead = [
  "session.created",
  "session.execution.started",
  "session.execution.succeeded",
  "session.execution.failed",
  "session.execution.interrupted",
  "session.deleted",
  "session.tool.input.started",
  "session.tool.success",
  "session.tool.failed",
  "permission.asked",
  "permission.replied",
  "form.created",
  "form.replied",
  "form.cancelled",
];

export function readServiceEvent(value: unknown): ServiceEvent | undefined {
  if (!isRecord(value) || typeof value.type !== "string" || !isRecord(value.data)) {
    return undefined;
  }
  const data = value.data;
  switch (value.type) {
    case "session.created":
      return withSession(data, (sessionIdentifier) => ({
        kind: "created",
        sessionIdentifier,
        parentIdentifier: identifierOrNothing(data.parentID),
        directory: isRecord(data.location)
          ? textOrNothing(data.location.directory, longestDirectory)
          : undefined,
      }));
    case "session.execution.started":
      return withSession(data, (sessionIdentifier) => ({ kind: "started", sessionIdentifier }));
    case "session.execution.succeeded":
      return withSession(data, (sessionIdentifier) => ({ kind: "succeeded", sessionIdentifier }));
    case "session.execution.failed":
      return withSession(data, (sessionIdentifier) => ({ kind: "failed", sessionIdentifier }));
    case "session.execution.interrupted":
      return withSession(data, (sessionIdentifier) => ({ kind: "interrupted", sessionIdentifier }));
    case "session.deleted":
      return withSession(data, (sessionIdentifier) => ({ kind: "deleted", sessionIdentifier }));
    case "session.tool.input.started":
      return withSession(data, (sessionIdentifier) => {
        const toolIdentifier = identifierOrNothing(data.id);
        const toolName = textOrNothing(data.name, longestToolName);
        return toolIdentifier === undefined || toolName === undefined
          ? undefined
          : { kind: "toolStarted", sessionIdentifier, toolIdentifier, toolName };
      });
    case "session.tool.success":
    case "session.tool.failed":
      return withSession(data, (sessionIdentifier) => {
        const toolIdentifier = identifierOrNothing(data.id);
        return toolIdentifier === undefined
          ? undefined
          : {
              kind: "toolEnded",
              sessionIdentifier,
              toolIdentifier,
              hasSucceeded: value.type === "session.tool.success",
            };
      });
    case "permission.asked":
      return withSession(data, (sessionIdentifier) => {
        const requestIdentifier = identifierOrNothing(data.id);
        return requestIdentifier === undefined || typeof data.action !== "string"
          ? undefined
          : {
              kind: "permissionAsked",
              sessionIdentifier,
              requestIdentifier,
              action: data.action,
              resources: Array.isArray(data.resources)
                ? data.resources.filter((resource) => typeof resource === "string")
                : [],
            };
      });
    case "permission.replied":
      return withSession(data, (sessionIdentifier) => {
        const requestIdentifier = identifierOrNothing(data.requestID);
        return requestIdentifier === undefined
          ? undefined
          : { kind: "permissionReplied", sessionIdentifier, requestIdentifier };
      });
    case "form.created":
      return isRecord(data.form) ? formCreated(data.form) : undefined;
    case "form.replied":
    case "form.cancelled":
      return withSession(data, (sessionIdentifier) => {
        const formIdentifier = identifierOrNothing(data.id);
        return formIdentifier === undefined
          ? undefined
          : { kind: "formClosed", sessionIdentifier, formIdentifier };
      });
    default:
      return undefined;
  }
}

function withSession(
  data: Record<string, unknown>,
  read: (sessionIdentifier: string) => ServiceEvent | undefined,
): ServiceEvent | undefined {
  const sessionIdentifier = identifierOrNothing(data.sessionID);
  return sessionIdentifier === undefined ? undefined : read(sessionIdentifier);
}

function formCreated(form: Record<string, unknown>): ServiceEvent | undefined {
  return withSession(form, (sessionIdentifier) => {
    const formIdentifier = identifierOrNothing(form.id);
    return formIdentifier === undefined
      ? undefined
      : { kind: "formCreated", sessionIdentifier, formIdentifier, question: questionOf(form) };
  });
}

function questionOf(form: Record<string, unknown>): QuestionOfAForm | undefined {
  if (!Array.isArray(form.fields) || form.fields.length !== 1) {
    return undefined;
  }
  const [field] = form.fields;
  if (
    !isRecord(field) ||
    field.type !== "string" ||
    typeof field.key !== "string" ||
    field.key.length > longestOptionValue ||
    constraintsAnOptionMayNotMeet.some((constraint) => field[constraint] !== undefined)
  ) {
    return undefined;
  }
  const options = Array.isArray(field.options) ? field.options.map(optionOf) : [];
  const kept = options.filter((option) => option !== undefined);
  if (
    kept.length === 0 ||
    kept.length !== options.length ||
    kept.length > mostOptionsOfAQuestion ||
    new Set(kept.map((option) => option.value)).size !== kept.length ||
    new Set(kept.map((option) => option.label.trim())).size !== kept.length
  ) {
    return undefined;
  }
  const text =
    textOrNothing(field.description, longestQuestion) ??
    textOrNothing(field.title, longestQuestion) ??
    textOrNothing(form.title, longestQuestion);
  return text === undefined ? undefined : { key: field.key, text, options: kept };
}

function optionOf(option: unknown): { value: string; label: string } | undefined {
  if (!isRecord(option) || typeof option.value !== "string") {
    return undefined;
  }
  const label = textOrNothing(option.label, longestLabel);
  return option.value.length > 0 && option.value.length <= longestOptionValue && label !== undefined
    ? { value: option.value, label }
    : undefined;
}

export function identifierOrNothing(value: unknown): string | undefined {
  return typeof value === "string" && identifierOfTheService.test(value) ? value : undefined;
}

function textOrNothing(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value.trim() !== "" && value.length <= longest
    ? value
    : undefined;
}
