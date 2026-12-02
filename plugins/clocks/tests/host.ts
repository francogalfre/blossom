import { type Exports, type Indicator, type Panel, plugin } from "@blossom/javascript";

import { clocks } from "../source/clocks";

const LARGEST_BODY = 1024 * 1024;

export interface Answer {
  status: number;
  body: string;
}

export interface Scope {
  isGranted?: boolean;
  isClockBroken?: boolean;
  settings?: Record<string, string>;
  seconds?: number;
  offsetSeconds?: number;
}

const DEFAULTS: Record<string, string> = { cities: "Tokyo, London, New York" };

export class Host {
  readonly asked: string[] = [];
  private readonly exports: Exports = plugin(clocks());

  constructor(readonly answers: Map<string, Answer>) {}

  indicator(scope: Scope = {}): Indicator {
    return this.within(scope, () => JSON.parse(this.exports.indicator()) as Indicator);
  }

  panel(scope: Scope = {}): Panel {
    return this.within(scope, () => JSON.parse(this.exports.panel()) as Panel);
  }

  describe(): unknown {
    return JSON.parse(this.exports.describe());
  }

  private within<Result>(scope: Scope, call: () => Result): Result {
    const values = Object.fromEntries(
      Object.entries(DEFAULTS).map(([key, value]) => {
        const kept = scope.settings?.[key] ?? "";
        return [key, kept.trim().length === 0 ? value : kept];
      }),
    );
    const moment = { seconds: scope.seconds ?? 0, offsetSeconds: scope.offsetSeconds ?? 0 };
    Object.assign(globalThis, {
      blossom: {
        fetch: (request: string) => this.fetched(request, scope.isGranted ?? true),
        read: () => JSON.stringify({ refused: "not_granted" }),
        list: () => JSON.stringify({ refused: "not_granted" }),
        now: () =>
          JSON.stringify(
            scope.isClockBroken === true ? { refused: "failed" } : { answered: moment },
          ),
        settings: () => JSON.stringify({ answered: { values } }),
      },
    });
    return call();
  }

  private fetched(request: string, isGranted: boolean): string {
    if (!isGranted) {
      return JSON.stringify({ refused: "not_granted" });
    }
    const { url } = JSON.parse(request) as { url: string };
    this.asked.push(url);
    const answer = this.answers.get(url);
    if (answer === undefined) {
      return JSON.stringify({ refused: "failed" });
    }
    if (answer.body.length > LARGEST_BODY) {
      return JSON.stringify({ refused: "too_large" });
    }
    return JSON.stringify({ answered: answer });
  }
}
