import { open } from "node:fs/promises";
import { isAbsolute } from "node:path";
import { isRecord, type LimitsReading, type LimitWindow } from "@blossom/adapter";

const countKind = '"token_count"';
const mainBucket = "codex";

export class RolloutLimits {
  readonly #largestEndInBytes: number;
  #transcriptPath: string | undefined;

  constructor(largestEndInBytes: number) {
    this.#largestEndInBytes = largestEndInBytes;
  }

  remember(transcriptPath: string | undefined): void {
    if (transcriptPath !== undefined && isAbsolute(transcriptPath)) {
      this.#transcriptPath = transcriptPath;
    }
  }

  async read(): Promise<LimitsReading> {
    if (this.#transcriptPath === undefined) {
      return { status: "unavailable" };
    }
    let end: string;
    try {
      end = await this.#end(this.#transcriptPath);
    } catch {
      return { status: "failed" };
    }
    const lines = end.split("\n").toReversed();
    for (const line of lines) {
      const windows = line.includes(countKind) ? windowsOf(line) : undefined;
      if (windows !== undefined) {
        return { status: "read", windows };
      }
    }
    return { status: "unavailable" };
  }

  async #end(path: string): Promise<string> {
    const file = await open(path, "r");
    try {
      const { size } = await file.stat();
      const length = Math.min(size, this.#largestEndInBytes);
      const buffer = Buffer.alloc(length);
      await file.read(buffer, 0, length, size - length);
      return buffer.toString("utf8");
    } finally {
      await file.close();
    }
  }
}

function windowsOf(line: string): LimitWindow[] | undefined {
  let entry: unknown;
  try {
    entry = JSON.parse(line);
  } catch {
    return undefined;
  }
  const payload = isRecord(entry) && entry.type === "event_msg" ? entry.payload : undefined;
  const limits =
    isRecord(payload) && payload.type === "token_count" ? payload.rate_limits : undefined;
  if (!isRecord(limits)) {
    return undefined;
  }
  const bucket = typeof limits.limit_id === "string" ? limits.limit_id : mainBucket;
  if (bucket !== mainBucket) {
    return undefined;
  }
  const windows = [limits.primary, limits.secondary].flatMap((window) => {
    const read = windowOf(bucket, window);
    return read === undefined ? [] : [read];
  });
  return windows.length > 0 ? windows : undefined;
}

function windowOf(bucket: string, window: unknown): LimitWindow | undefined {
  if (
    !isRecord(window) ||
    typeof window.used_percent !== "number" ||
    typeof window.window_minutes !== "number" ||
    typeof window.resets_at !== "number"
  ) {
    return undefined;
  }
  return {
    bucket,
    usedPercent: window.used_percent,
    windowMinutes: window.window_minutes,
    resetsAt: window.resets_at,
  };
}
