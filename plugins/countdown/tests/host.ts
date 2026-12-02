import { type Exports, type Indicator, type Panel, plugin } from "@blossom/javascript";

import { countdown } from "../source/countdown";

export interface Scope {
  isClockBroken?: boolean;
  settings?: Record<string, string>;
  seconds?: number;
  offsetSeconds?: number;
}

const DEFAULTS: Record<string, string> = { name: "Launch", date: "" };

export class Host {
  readonly reached: string[] = [];
  private readonly exports: Exports = plugin(countdown());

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
    const refused = (name: string) => () => {
      this.reached.push(name);
      return JSON.stringify({ refused: "not_granted" });
    };
    Object.assign(globalThis, {
      blossom: {
        fetch: refused("fetch"),
        read: refused("read"),
        list: refused("list"),
        now: () =>
          JSON.stringify(
            scope.isClockBroken === true ? { refused: "failed" } : { answered: moment },
          ),
        settings: () => JSON.stringify({ answered: { values } }),
      },
    });
    return call();
  }
}
