import type { LimitsReading } from "@blossom/adapter";

const secondsInAMinute = 60;
const secondsInAnHour = 3_600;
const secondsInADay = 86_400;
const fiveHours = 300;
const week = 10_080;
const secondsPerPointOfTheFiveHours = 90;
const secondsPerPointOfTheWeek = 600;
const mostPercent = 100;

interface Plan {
  fiveHours: number;
  week: number;
}

const plans: Record<string, Plan> = {
  aurora: { fiveHours: 74, week: 31 },
  borealis: { fiveHours: 38, week: 12 },
};

export class MockLimits {
  readonly #startedAt: number;

  constructor(startedAtInMilliseconds: number) {
    this.#startedAt = Math.floor(startedAtInMilliseconds / 1000);
  }

  read(agentId: string, nowInMilliseconds: number): LimitsReading {
    const plan = plans[agentId];
    if (plan === undefined) {
      return { status: "unavailable" };
    }
    const elapsed = Math.max(Math.floor(nowInMilliseconds / 1000) - this.#startedAt, 0);
    return {
      status: "read",
      windows: [
        {
          bucket: "five_hour",
          usedPercent: Math.min(
            plan.fiveHours + Math.floor(elapsed / secondsPerPointOfTheFiveHours),
            mostPercent,
          ),
          windowMinutes: fiveHours,
          resetsAt: this.#startedAt + 2 * secondsInAnHour + 10 * secondsInAMinute,
        },
        {
          bucket: "seven_day",
          usedPercent: Math.min(
            plan.week + Math.floor(elapsed / secondsPerPointOfTheWeek),
            mostPercent,
          ),
          windowMinutes: week,
          resetsAt: this.#startedAt + 3 * secondsInADay + 12 * secondsInAnHour,
        },
      ],
    };
  }
}
