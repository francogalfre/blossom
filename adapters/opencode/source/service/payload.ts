import { isRecord } from "@blossom/adapter";
import type { QuestionOfAForm, ServiceEvent } from "./event.ts";

const mostOptionsOfAQuestion = 4;
const longestOptionValue = 128;

export const typesOfTheEventsRead = [
  "session.created",
  "session.status",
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
        parentIdentifier: textOrNothing(data.parentID),
        directory: isRecord(data.location) ? textOrNothing(data.location.directory) : undefined,
      }));
    case "session.status":
      return withSession(data, (sessionIdentifier) => {
        const status = isRecord(data.status) ? data.status.type : undefined;
        return status === "busy" || status === "idle" || status === "retry"
          ? { kind: "status", sessionIdentifier, status }
          : undefined;
      });
    case "session.execution.failed":
      return withSession(data, (sessionIdentifier) => ({ kind: "failed", sessionIdentifier }));
    case "session.execution.interrupted":
      return withSession(data, (sessionIdentifier) => ({ kind: "interrupted", sessionIdentifier }));
    case "session.deleted":
      return withSession(data, (sessionIdentifier) => ({ kind: "deleted", sessionIdentifier }));
    case "session.tool.input.started":
      return withSession(data, (sessionIdentifier) =>
        typeof data.id === "string" && typeof data.name === "string"
          ? { kind: "toolStarted", sessionIdentifier, toolIdentifier: data.id, toolName: data.name }
          : undefined,
      );
    case "session.tool.success":
    case "session.tool.failed":
      return withSession(data, (sessionIdentifier) =>
        typeof data.id === "string"
          ? {
              kind: "toolEnded",
              sessionIdentifier,
              toolIdentifier: data.id,
              hasSucceeded: value.type === "session.tool.success",
            }
          : undefined,
      );
    case "permission.asked":
      return withSession(data, (sessionIdentifier) =>
        typeof data.id === "string" && typeof data.action === "string"
          ? {
              kind: "permissionAsked",
              sessionIdentifier,
              requestIdentifier: data.id,
              action: data.action,
              resources: Array.isArray(data.resources)
                ? data.resources.filter((resource) => typeof resource === "string")
                : [],
            }
          : undefined,
      );
    case "permission.replied":
      return withSession(data, (sessionIdentifier) =>
        typeof data.requestID === "string"
          ? { kind: "permissionReplied", sessionIdentifier, requestIdentifier: data.requestID }
          : undefined,
      );
    case "form.created":
      return formCreated(data.form);
    case "form.replied":
    case "form.cancelled":
      return withSession(data, (sessionIdentifier) =>
        typeof data.id === "string"
          ? { kind: "formClosed", sessionIdentifier, formIdentifier: data.id }
          : undefined,
      );
    default:
      return undefined;
  }
}

function withSession(
  data: Record<string, unknown>,
  read: (sessionIdentifier: string) => ServiceEvent | undefined,
): ServiceEvent | undefined {
  return typeof data.sessionID === "string" && data.sessionID !== ""
    ? read(data.sessionID)
    : undefined;
}

function formCreated(form: unknown): ServiceEvent | undefined {
  if (!isRecord(form) || typeof form.id !== "string" || typeof form.sessionID !== "string") {
    return undefined;
  }
  return {
    kind: "formCreated",
    sessionIdentifier: form.sessionID,
    formIdentifier: form.id,
    question: questionOf(form),
  };
}

function questionOf(form: Record<string, unknown>): QuestionOfAForm | undefined {
  if (!Array.isArray(form.fields) || form.fields.length !== 1) {
    return undefined;
  }
  const [field] = form.fields;
  if (!isRecord(field) || field.type !== "string" || typeof field.key !== "string") {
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
    textOrNothing(field.description) ?? textOrNothing(field.title) ?? textOrNothing(form.title);
  if (text === undefined) {
    return undefined;
  }
  return {
    key: field.key,
    text,
    options: kept,
  };
}

function optionOf(option: unknown): { value: string; label: string } | undefined {
  if (!isRecord(option) || typeof option.value !== "string" || typeof option.label !== "string") {
    return undefined;
  }
  return option.value.length > 0 &&
    option.value.length <= longestOptionValue &&
    option.label.trim() !== ""
    ? { value: option.value, label: option.label }
    : undefined;
}

function textOrNothing(value: unknown): string | undefined {
  return typeof value === "string" && value.trim() !== "" ? value : undefined;
}
