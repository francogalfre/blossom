import { type ChildProcessByStdio, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import type { Readable, Writable } from "node:stream";
import { isRecord, type LimitsReading, type LimitWindow } from "@blossom/adapter";

export interface ProbeOptions {
  program: string;
  environment: NodeJS.ProcessEnv;
  patienceInMilliseconds: number;
  idleInMilliseconds: number;
}

const probeArguments = [
  "--print",
  "--verbose",
  "--input-format",
  "stream-json",
  "--output-format",
  "stream-json",
  "--no-session-persistence",
  "--tools",
  "",
  "--strict-mcp-config",
  "--settings",
  '{"disableAllHooks":true}',
];

const variablesOfASession = [
  "CLAUDE_CODE_ENTRYPOINT",
  "CLAUDECODE",
  "CLAUDE_CODE_SSE_PORT",
  "CLAUDE_PROJECT_DIR",
];

const windowLengths: [string, number][] = [
  ["five_hour", 300],
  ["seven_day", 10_080],
];

const millisecondsInASecond = 1000;

type Probe = ChildProcessByStdio<Writable, Readable, null>;

interface Waiting {
  answer: (response: unknown) => void;
  refuse: () => void;
}

export class UsageProbe {
  readonly #options: ProbeOptions;
  readonly #waiting = new Map<string, Waiting>();
  #child: Probe | undefined;
  #isInitialized = false;
  #askedCount = 0;
  #idle: ReturnType<typeof setTimeout> | undefined;

  constructor(options: ProbeOptions) {
    this.#options = options;
  }

  async read(): Promise<LimitsReading> {
    clearTimeout(this.#idle);
    try {
      const child = this.#child ?? this.#start();
      if (!this.#isInitialized) {
        await this.#ask(child, { subtype: "initialize" });
        this.#isInitialized = true;
      }
      return readingOf(await this.#ask(child, { subtype: "get_usage", skip_behaviors: true }));
    } catch {
      this.stop();
      return { status: "failed" };
    } finally {
      this.#idle = setTimeout(() => this.stop(), this.#options.idleInMilliseconds);
      this.#idle.unref();
    }
  }

  stop(): void {
    clearTimeout(this.#idle);
    const child = this.#child;
    this.#forget(child);
    child?.stdin.end();
    child?.kill();
  }

  #start(): Probe {
    const environment = { ...this.#options.environment };
    for (const variable of variablesOfASession) {
      delete environment[variable];
    }
    const child = spawn(this.#options.program, probeArguments, {
      env: environment,
      stdio: ["pipe", "pipe", "ignore"],
    });
    this.#child = child;
    this.#isInitialized = false;
    child.on("error", () => this.#forget(child));
    child.on("exit", () => this.#forget(child));
    child.stdin.on("error", () => this.#forget(child));
    createInterface({ input: child.stdout }).on("line", (line) => this.#hear(line));
    return child;
  }

  #ask(child: Probe, request: object): Promise<unknown> {
    this.#askedCount += 1;
    const requestIdentifier = `blossom-${this.#askedCount}`;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.#waiting.delete(requestIdentifier);
        reject(new Error("the probe did not answer in time"));
      }, this.#options.patienceInMilliseconds);
      this.#waiting.set(requestIdentifier, {
        answer: (response) => {
          clearTimeout(timer);
          resolve(response);
        },
        refuse: () => {
          clearTimeout(timer);
          reject(new Error("the probe refused or ended"));
        },
      });
      child.stdin.write(
        `${JSON.stringify({ type: "control_request", request_id: requestIdentifier, request })}\n`,
      );
    });
  }

  #hear(line: string): void {
    let message: unknown;
    try {
      message = JSON.parse(line);
    } catch {
      return;
    }
    const response =
      isRecord(message) && message.type === "control_response" ? message.response : undefined;
    if (!isRecord(response) || typeof response.request_id !== "string") {
      return;
    }
    const waiting = this.#waiting.get(response.request_id);
    this.#waiting.delete(response.request_id);
    if (response.subtype === "success") {
      waiting?.answer(response.response);
    } else {
      waiting?.refuse();
    }
  }

  #forget(child: Probe | undefined): void {
    if (child === undefined || child !== this.#child) {
      return;
    }
    this.#child = undefined;
    this.#isInitialized = false;
    const waiting = [...this.#waiting.values()];
    this.#waiting.clear();
    for (const each of waiting) {
      each.refuse();
    }
  }
}

function readingOf(usage: unknown): LimitsReading {
  if (!isRecord(usage)) {
    return { status: "failed" };
  }
  if (usage.rate_limits_available === false) {
    return { status: "unavailable" };
  }
  const limits = isRecord(usage.rate_limits) ? usage.rate_limits : {};
  const windows = windowLengths.flatMap(([bucket, windowMinutes]): LimitWindow[] => {
    const window = limits[bucket];
    if (!isRecord(window) || typeof window.utilization !== "number") {
      return [];
    }
    const resetsAt =
      typeof window.resets_at === "string" ? Date.parse(window.resets_at) : Number.NaN;
    if (Number.isNaN(resetsAt)) {
      return [];
    }
    return [
      {
        bucket,
        usedPercent: window.utilization,
        windowMinutes,
        resetsAt: Math.floor(resetsAt / millisecondsInASecond),
      },
    ];
  });
  return { status: "read", windows };
}
