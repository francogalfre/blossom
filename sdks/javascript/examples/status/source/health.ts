import { Refusal, StageStatus, network, parse } from "@blossom/javascript";

import type { Service } from "./service";

const ANSWERED = 200;

export const Health = {
  operational: "Operational",
  degraded: "Degraded",
  partialOutage: "Partial outage",
  majorOutage: "Major outage",
  maintenance: "Maintenance",
  unknown: "Unknown state",
  unreachable: "Unreachable",
  unreadable: "Unreadable",
  notChecked: "Not checked",
} as const;

export type Health = (typeof Health)[keyof typeof Health];

const INDICATED = new Map<string, Health>([
  ["none", Health.operational],
  ["minor", Health.degraded],
  ["major", Health.partialOutage],
  ["critical", Health.majorOutage],
  ["maintenance", Health.maintenance],
]);

export function healthOf(service: Service): Health {
  const reply = network.get(service.address(), { accept: "application/json" });
  if ("refused" in reply) {
    return reply.refused === Refusal.notGranted ? Health.notChecked : Health.unreachable;
  }
  if (reply.answered.status !== ANSWERED) {
    return Health.unreachable;
  }
  const indicator = field(field(parse(reply.answered.body), "status"), "indicator");
  if (typeof indicator !== "string" || !indicator.isWellFormed()) {
    return Health.unreadable;
  }
  return INDICATED.get(indicator) ?? Health.unknown;
}

export function statusOf(health: Health): StageStatus | null {
  if (health === Health.operational) {
    return StageStatus.completed;
  }
  return hasAnIncident(health) ? StageStatus.failed : null;
}

export function hasAnIncident(health: Health): boolean {
  return (
    health === Health.degraded || health === Health.partialOutage || health === Health.majorOutage
  );
}

export function isUnknown(health: Health): boolean {
  return health === Health.unknown || health === Health.unreachable || health === Health.unreadable;
}

function field(value: unknown, name: string): unknown {
  if (Array.isArray(value)) {
    return value.length === 1 ? value[0] : undefined;
  }
  const isRead =
    typeof value === "object" &&
    value !== null &&
    Object.keys(value).every((key) => key.isWellFormed()) &&
    Object.hasOwn(value, name);
  if (isRead) {
    return (value as Record<string, unknown>)[name];
  }
  return undefined;
}
