import type { HookEvent } from "../hook/event.ts";

export function subagentsAfter(
  event: HookEvent,
  running: ReadonlySet<string>,
): ReadonlySet<string> {
  const subagentIdentifier = event.subagentIdentifier;
  switch (event.name) {
    case "SubagentStart":
      return event.agentType && subagentIdentifier !== undefined
        ? new Set(running).add(subagentIdentifier)
        : running;
    case "SubagentStop":
      return subagentIdentifier !== undefined && running.has(subagentIdentifier)
        ? new Set([...running].filter((identifier) => identifier !== subagentIdentifier))
        : running;
    case "Stop":
      return event.hasRunningSubagent || subagentIdentifier !== undefined ? running : new Set();
    case "StopFailure":
      return new Set();
    default:
      return running;
  }
}
