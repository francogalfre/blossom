import { Refusal, network, parse } from "@blossom/javascript";

const FOUND = 200;
const TOO_MANY_REQUESTS = 429;

export type Failure =
  | { kind: "notGranted" }
  | { kind: "limited" }
  | { kind: "unreachable" }
  | { kind: "unreadable" };

export function fetched(address: string): { kind: "answered"; document: unknown } | Failure {
  const reply = network.get(address, { accept: "application/json" });
  if ("refused" in reply) {
    switch (reply.refused) {
      case Refusal.notGranted:
        return { kind: "notGranted" };
      case Refusal.tooLarge:
        return { kind: "unreadable" };
      default:
        return { kind: "unreachable" };
    }
  }
  if (reply.answered.status === TOO_MANY_REQUESTS) {
    return { kind: "limited" };
  }
  if (reply.answered.status !== FOUND) {
    return { kind: "unreachable" };
  }
  const document = parse(reply.answered.body);
  return document === undefined ? { kind: "unreadable" } : { kind: "answered", document };
}

export function field(value: unknown, name: string): unknown {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return undefined;
  }
  return Object.hasOwn(value, name) ? (value as Record<string, unknown>)[name] : undefined;
}

export function within(value: unknown, lowest: number, highest: number): number | null {
  return typeof value === "number" && value >= lowest && value <= highest ? value : null;
}
