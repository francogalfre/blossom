import type { Host, PlanEntryStatus } from "@blossom/adapter";

export interface Beat {
  afterMilliseconds: number;
  statuses?: PlanEntryStatus[];
  output?: string;
  subagents?: number;
}

export interface Turn {
  sessionId: string;
  context: string[];
  steps: string[];
  beats: Beat[];
}

export function narrate(host: Host, turn: Turn): void {
  host.reportContext(turn.sessionId, turn.context);
  for (const beat of turn.beats) {
    setTimeout(() => {
      play(host, turn, beat);
    }, beat.afterMilliseconds);
  }
}

function play(host: Host, turn: Turn, beat: Beat): void {
  const { statuses, output, subagents } = beat;
  if (statuses !== undefined) {
    host.reportPlan(
      turn.sessionId,
      turn.steps.map((content, index) => ({ content, status: statuses[index] ?? "pending" })),
    );
  }
  if (output !== undefined) {
    host.reportOutput(turn.sessionId, output);
  }
  if (subagents !== undefined) {
    host.reportSubagents(turn.sessionId, subagents);
  }
}
