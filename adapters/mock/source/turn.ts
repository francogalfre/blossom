import type { Host, PlanEntry, PlanEntryStatus, SessionStatus } from "@blossom/adapter";

interface Beat {
  afterMilliseconds: number;
  status?: SessionStatus;
  plan?: [string, PlanEntryStatus][];
  output?: string;
  subagents?: number;
}

export interface Turn {
  sessionId: string;
  context?: string[];
  beats: Beat[];
}

export function narrate(host: Host, turn: Turn, cancellation: AbortSignal): void {
  if (turn.context !== undefined) {
    host.reportContext(turn.sessionId, turn.context);
  }
  const timers = turn.beats.map((beat) =>
    setTimeout(() => {
      play(host, turn.sessionId, beat);
    }, beat.afterMilliseconds),
  );
  cancellation.addEventListener(
    "abort",
    () => {
      for (const timer of timers) {
        clearTimeout(timer);
      }
    },
    { once: true },
  );
}

function play(host: Host, sessionId: string, beat: Beat): void {
  const { status, plan, output, subagents } = beat;
  if (status !== undefined) {
    host.updateSession(sessionId, status);
  }
  if (plan !== undefined) {
    host.reportPlan(sessionId, plan.map(entryOf));
  }
  if (output !== undefined) {
    host.reportOutput(sessionId, output);
  }
  if (subagents !== undefined) {
    host.reportSubagents(sessionId, subagents);
  }
}

function entryOf([content, status]: [string, PlanEntryStatus]): PlanEntry {
  return { content, status };
}
