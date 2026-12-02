export type LimitsSource = "files" | "command";

export interface LimitWindow {
  bucket: string;
  usedPercent: number;
  windowMinutes: number;
  resetsAt: number;
}

export type LimitsReading =
  | { status: "read"; windows: LimitWindow[] }
  | { status: "unavailable" }
  | { status: "failed" };

export type LimitsReader = (agentId: string) => Promise<LimitsReading>;
