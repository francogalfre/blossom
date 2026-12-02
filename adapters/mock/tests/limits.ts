import { expect, test } from "bun:test";
import { MockLimits } from "../source/limits.ts";

const startedAt = 1_796_000_000_000;
const minute = 60_000;

function shares(limits: MockLimits, agentId: string, afterMinutes: number): number[] {
  const reading = limits.read(agentId, startedAt + afterMinutes * minute);
  return reading.status === "read" ? reading.windows.map((window) => window.usedPercent) : [];
}

test("the five hours of aurora pass 75 percent a minute and a half after the start", () => {
  const limits = new MockLimits(startedAt);

  expect(shares(limits, "aurora", 0)).toEqual([74, 31]);
  expect(shares(limits, "aurora", 1)).toEqual([74, 31]);
  expect(shares(limits, "aurora", 1.5)).toEqual([75, 31]);
  expect(shares(limits, "aurora", 3)).toEqual([76, 31]);
  expect(shares(limits, "aurora", 10)).toEqual([80, 32]);
});

test("each window has its length and a reset after the start", () => {
  const reading = new MockLimits(startedAt).read("aurora", startedAt);

  expect(reading).toEqual({
    status: "read",
    windows: [
      { bucket: "five_hour", usedPercent: 74, windowMinutes: 300, resetsAt: 1_796_007_800 },
      { bucket: "seven_day", usedPercent: 31, windowMinutes: 10_080, resetsAt: 1_796_302_400 },
    ],
  });
});

test("borealis has limits of its own and another agent has none", () => {
  const limits = new MockLimits(startedAt);

  expect(shares(limits, "borealis", 0)).toEqual([38, 12]);
  expect(limits.read("cirrus", startedAt)).toEqual({ status: "unavailable" });
});
