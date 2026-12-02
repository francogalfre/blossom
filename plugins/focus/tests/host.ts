import {
  type Alert,
  type Awakening,
  type Exports,
  type Indicator,
  type Panel,
  plugin,
  waking,
} from "@blossom/javascript";

import { focus } from "../source/focus";

const SHORTEST_ALARM = 60;
const LONGEST_ALARM = 86_400;
const LONGEST_KEPT = 4096;

export class Host {
  kept = "";
  alarm: number | null = null;
  seconds = 1_796_119_200;
  offsetSeconds = 0;
  isAlerting = true;
  settings: Record<string, string> = {};
  private readonly exports: Exports;
  private readonly woken: () => string;

  constructor() {
    const pomodoro = focus();
    this.exports = plugin(pomodoro.plugin);
    this.woken = waking(pomodoro.wake);
  }

  describe(): unknown {
    return JSON.parse(this.exports.describe());
  }

  indicator(): Indicator {
    return this.within(() => JSON.parse(this.exports.indicator()) as Indicator);
  }

  panel(): Panel {
    return this.within(() => JSON.parse(this.exports.panel()) as Panel);
  }

  command(commandId: string): Panel {
    return this.within(
      () =>
        (JSON.parse(this.exports.command(JSON.stringify({ commandId }))) as { panel: Panel }).panel,
    );
  }

  wake(): Alert | null {
    return this.within(() => (JSON.parse(this.woken()) as Awakening).alert ?? null);
  }

  pass(seconds: number): void {
    this.seconds += seconds;
  }

  private within<Result>(call: () => Result): Result {
    const defaults: Record<string, string> = {
      focus: "25",
      break: "5",
      long: "15",
      continues: "yes",
    };
    const values = Object.fromEntries(
      Object.entries(defaults).map(([key, value]) => {
        const chosen = this.settings[key] ?? "";
        return [key, chosen.trim().length === 0 ? value : chosen];
      }),
    );
    Object.assign(globalThis, {
      blossom: {
        now: () =>
          JSON.stringify({
            answered: { seconds: this.seconds, offsetSeconds: this.offsetSeconds },
          }),
        settings: () => JSON.stringify({ answered: { values } }),
        recall: () => JSON.stringify({ answered: { text: this.kept } }),
        remember: (request: string) => {
          const { text } = JSON.parse(request) as { text: string };
          if (Buffer.byteLength(text, "utf8") > LONGEST_KEPT) {
            return JSON.stringify({ refused: "too_large" });
          }
          this.kept = text;
          return JSON.stringify({ answered: { text } });
        },
        alarm: (request: string) => {
          if (!this.isAlerting) {
            return JSON.stringify({ refused: "not_granted" });
          }
          const { at } = JSON.parse(request) as { at?: number };
          if (at === undefined) {
            this.alarm = null;
            return JSON.stringify({ answered: {} });
          }
          if (at < this.seconds + SHORTEST_ALARM || at > this.seconds + LONGEST_ALARM) {
            return JSON.stringify({ refused: "not_allowed" });
          }
          this.alarm = at;
          return JSON.stringify({ answered: { at } });
        },
      },
    });
    return call();
  }
}
