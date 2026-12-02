import { Refusal, network, parse } from "@blossom/javascript";

const FOUND = 200;
const TOO_MANY_REQUESTS = 429;

export type Failure = "notGranted" | "limited" | "unreachable" | "unreadable";

type Answer = { kind: "read"; value: unknown } | { kind: "failed"; failure: Failure };

export function asked(url: string): Answer {
  const reply = network.get(url, { accept: "application/json" });
  if ("refused" in reply) {
    switch (reply.refused) {
      case Refusal.notGranted:
        return { kind: "failed", failure: "notGranted" };
      case Refusal.tooLarge:
        return { kind: "failed", failure: "unreadable" };
      default:
        return { kind: "failed", failure: "unreachable" };
    }
  }
  if (reply.answered.status === TOO_MANY_REQUESTS) {
    return { kind: "failed", failure: "limited" };
  }
  if (reply.answered.status !== FOUND) {
    return { kind: "failed", failure: "unreachable" };
  }
  const value = parse(reply.answered.body);
  return value === undefined ? { kind: "failed", failure: "unreadable" } : { kind: "read", value };
}

export function field(value: unknown, name: string): unknown {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return undefined;
  }
  return Object.hasOwn(value, name) ? (value as Record<string, unknown>)[name] : undefined;
}
