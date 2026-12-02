import { LONGEST_FOCUS, LONGEST_LONG_BREAK } from "./choice";

export type Phase = "focus" | "break" | "long";
export type Mode = "idle" | "running" | "paused" | "ready";

export interface Kept {
  phase: Phase;
  mode: Mode;
  end: number;
  left: number;
  cycle: number;
  day: number;
  count: number;
  ended: Phase | null;
}

export const FOCUSES_BEFORE_THE_LONG_BREAK = 4;

const PHASES: readonly string[] = ["focus", "break", "long"];
const MODES: readonly string[] = ["idle", "running", "paused", "ready"];
const LATEST_MOMENT = 253_402_300_799;
const LONGEST_SEGMENT = Math.max(LONGEST_FOCUS, LONGEST_LONG_BREAK) * 60;

export const FRESH: Kept = {
  phase: "focus",
  mode: "idle",
  end: 0,
  left: 0,
  cycle: 0,
  day: 0,
  count: 0,
  ended: null,
};

export function read(text: string, now: number): Kept {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return FRESH;
  }
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return FRESH;
  }
  const fields = value as Record<string, unknown>;
  const phase = fields["phase"];
  const mode = fields["mode"];
  const ended = fields["ended"];
  const end = whole(fields["end"], 0, LATEST_MOMENT);
  const left = whole(fields["left"], 0, LONGEST_SEGMENT);
  const cycle = whole(fields["cycle"], 0, FOCUSES_BEFORE_THE_LONG_BREAK - 1);
  const day = whole(fields["day"], -Number.MAX_SAFE_INTEGER, Number.MAX_SAFE_INTEGER);
  const count = whole(fields["count"], 0, Number.MAX_SAFE_INTEGER);
  const isEnded = ended === null || (typeof ended === "string" && PHASES.includes(ended));
  if (
    typeof phase !== "string" ||
    !PHASES.includes(phase) ||
    typeof mode !== "string" ||
    !MODES.includes(mode) ||
    !isEnded ||
    end === null ||
    left === null ||
    cycle === null ||
    day === null ||
    count === null
  ) {
    return FRESH;
  }
  const kept: Kept = {
    phase: phase as Phase,
    mode: mode as Mode,
    end,
    left,
    cycle,
    day,
    count,
    ended: ended as Phase | null,
  };
  const isRunningSoundly = kept.mode !== "running" || (end > 0 && end - now <= LONGEST_SEGMENT);
  const isPausedSoundly = kept.mode !== "paused" || left > 0;
  return isRunningSoundly && isPausedSoundly ? kept : FRESH;
}

export function written(kept: Kept): string {
  return JSON.stringify({
    phase: kept.phase,
    mode: kept.mode,
    end: kept.end,
    left: kept.left,
    cycle: kept.cycle,
    day: kept.day,
    count: kept.count,
    ended: kept.ended,
  });
}

function whole(value: unknown, least: number, most: number): number | null {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= least && value <= most
    ? value
    : null;
}
