import { JsonKind, Refusal, StageStatus, network, parse } from "@blossom/assemblyscript";

import { Service } from "./service";

const ANSWERED: u16 = 200;

export enum Health {
  Operational,
  Degraded,
  PartialOutage,
  MajorOutage,
  Maintenance,
  Unknown,
  Unreachable,
  Unreadable,
  NotChecked,
}

export function healthOf(service: Service): Health {
  const headers = new Map<string, string>();
  headers.set("accept", "application/json");
  const reply = network.get(service.address(), headers);
  const response = reply.answer;
  if (response === null) {
    return reply.refusal == Refusal.notGranted ? Health.NotChecked : Health.Unreachable;
  }
  if (response.status != ANSWERED) {
    return Health.Unreachable;
  }
  const indicator = indicatorOf(response.body);
  return indicator === null ? Health.Unreadable : fromIndicator(indicator);
}

function indicatorOf(body: string): string | null {
  const page = parse(body);
  if (page === null || page.kind != JsonKind.Fields) {
    return null;
  }
  const status = page.field("status");
  if (status === null || status.kind != JsonKind.Fields) {
    return null;
  }
  const indicator = status.field("indicator");
  if (indicator === null) {
    return null;
  }
  return indicator.string();
}

export function labelOf(health: Health): string {
  switch (health) {
    case Health.Operational:
      return "Operational";
    case Health.Degraded:
      return "Degraded";
    case Health.PartialOutage:
      return "Partial outage";
    case Health.MajorOutage:
      return "Major outage";
    case Health.Maintenance:
      return "Maintenance";
    case Health.Unknown:
      return "Unknown state";
    case Health.Unreachable:
      return "Unreachable";
    case Health.Unreadable:
      return "Unreadable";
    default:
      return "Not checked";
  }
}

export function statusOf(health: Health): string | null {
  if (health == Health.Operational) {
    return StageStatus.completed;
  }
  if (hasAnIncident(health)) {
    return StageStatus.failed;
  }
  return null;
}

export function hasAnIncident(health: Health): boolean {
  return (
    health == Health.Degraded || health == Health.PartialOutage || health == Health.MajorOutage
  );
}

export function isUnknown(health: Health): boolean {
  return health == Health.Unknown || health == Health.Unreachable || health == Health.Unreadable;
}

function fromIndicator(indicator: string): Health {
  if (indicator == "none") {
    return Health.Operational;
  }
  if (indicator == "minor") {
    return Health.Degraded;
  }
  if (indicator == "major") {
    return Health.PartialOutage;
  }
  if (indicator == "critical") {
    return Health.MajorOutage;
  }
  if (indicator == "maintenance") {
    return Health.Maintenance;
  }
  return Health.Unknown;
}
