import { expect, test } from "bun:test";

import type { Panel } from "@blossom/javascript";

import { Host } from "./host";

const INTERVAL = 50 * 60;
const TEN_IN_THE_MORNING = 1_796_119_200;
const HALF_PAST_FIVE = TEN_IN_THE_MORNING + 7.5 * 3600;
const TEN_TO_TEN_THE_NEXT_DAY = TEN_IN_THE_MORNING + 86_400 - 600;
const STANDING = {
  title: "Time to stand up.",
  detail: "Stand up, stretch and walk for a few minutes.",
};
const RESTING = { title: "Rest your eyes.", detail: "Look at something far away for 20 seconds." };
const PLAIN = /^[\x20-\x7e]+$/;

function chips(panel: Panel): string[] {
  return (panel.blocks ?? []).flatMap((block) =>
    block.block === "chips" ? block.chips.map((chip) => chip.label) : [],
  );
}

function texts(value: unknown): string[] {
  if (typeof value === "string") {
    return [value];
  }
  if (typeof value === "object" && value !== null) {
    return Object.values(value).flatMap(texts);
  }
  return [];
}

test("it speaks the second version and asks for alerts and nothing else", () => {
  expect(new Host().describe()).toMatchObject({
    contractVersion: 2,
    displayName: "Breaks",
    contributions: {
      indicator: true,
      panel: true,
      commands: [
        { commandId: "snooze", title: "Snooze 10 minutes" },
        { commandId: "skip", title: "Skip the next break" },
      ],
    },
    permissions: { alerts: true },
  });
});

test("the next break is an interval away and the alarm is set there", () => {
  const host = new Host();

  expect(host.indicator()).toEqual({
    label: "Next break",
    value: "Now",
    timer: { until: TEN_IN_THE_MORNING + INTERVAL },
  });
  expect(host.alarm).toBe(TEN_IN_THE_MORNING + INTERVAL);
});

test("at the break it alerts, standing and resting in turn, and sets the next", () => {
  const host = new Host();
  host.indicator();
  host.pass(INTERVAL);

  expect(host.wake()).toEqual(STANDING);
  expect(host.alarm).toBe(host.seconds + INTERVAL);
  expect(host.wake()).toBeNull();

  host.pass(INTERVAL);
  expect(host.wake()).toEqual(RESTING);
});

test("an indicator asked at the break does not take the alert from the wake", () => {
  const host = new Host();
  host.indicator();
  host.pass(INTERVAL);
  host.indicator();

  expect(host.wake()).toEqual(STANDING);
});

test("a skipped break says nothing and the one after it does", () => {
  const host = new Host();
  const panel = host.command("skip");
  expect(chips(panel)).toContain("The next break is skipped");
  host.pass(INTERVAL);

  expect(host.wake()).toBeNull();
  host.pass(INTERVAL);
  expect(host.wake()).toEqual(STANDING);
});

test("snoozing moves the break ten minutes from now", () => {
  const host = new Host();
  host.indicator();
  host.pass(INTERVAL);
  host.command("snooze");

  expect(host.indicator().timer).toEqual({ until: host.seconds + 600 });
  expect(host.wake()).toBeNull();
  host.pass(600);
  expect(host.wake()).toEqual(STANDING);
});

test("past the working hours the next break is an interval into the next day", () => {
  const host = new Host();
  host.seconds = HALF_PAST_FIVE;

  expect(host.indicator().timer).toEqual({ until: TEN_TO_TEN_THE_NEXT_DAY });
  expect(host.alarm).toBe(TEN_TO_TEN_THE_NEXT_DAY);
});

test("working hours are read in the local time of the Mac", () => {
  const host = new Host();
  host.offsetSeconds = 9 * 3600;

  expect(host.indicator().timer).toEqual({ until: TEN_IN_THE_MORNING + 14 * 3600 + INTERVAL });
});

test("settings out of their form fall back to their defaults and say so", () => {
  const host = new Host();
  host.settings = { interval: "0", hours: "9-18" };
  const panel = host.panel();

  expect(panel.subtitle).toBe("Every 50 minutes, from 09:00 to 18:00");
  expect(chips(panel)).toEqual([
    "Minutes between breaks are 1 to 240, so 50 is used",
    "Working hours are written as 09:00-18:00, so 09:00-18:00 is used",
  ]);
  host.settings = { hours: "18:00-09:00" };
  expect(chips(host.panel())).toEqual([
    "Working hours are written as 09:00-18:00, so 09:00-18:00 is used",
  ]);
});

test("without alerts it says what it misses", () => {
  const host = new Host();
  host.isAlerting = false;

  expect(host.indicator()).toEqual({ label: "Next break", value: "Needs alerts" });
  expect(chips(host.panel())).toContain("Alerts are off, so it cannot remind you");
});

test("a break that passed while Blossom was closed is said once when it wakes", () => {
  const before = new Host();
  before.indicator();
  const after = new Host();
  after.kept = before.kept;
  after.seconds = before.seconds + INTERVAL + 1200;

  expect(after.wake()).toEqual(STANDING);
  expect(after.wake()).toBeNull();
  expect(after.indicator().timer).toEqual({ until: after.seconds + INTERVAL });
});

test("a text it did not keep, or kept broken, schedules again without failing", () => {
  for (const kept of [
    "garbage",
    "{",
    "[]",
    "x".repeat(4096),
    '{"next":"soon","count":0,"skip":false,"due":false}',
    '{"next":1e300,"count":0,"skip":false,"due":true}',
    '{"next":99999999999,"count":0,"skip":false,"due":true}',
    '{"next":1796119200,"count":-1,"skip":false,"due":true}',
  ]) {
    const host = new Host();
    host.kept = kept;

    expect(host.indicator().timer).toEqual({ until: TEN_IN_THE_MORNING + INTERVAL });
    expect(host.wake()).toBeNull();
    for (const text of texts(host.panel())) {
      expect(text).toMatch(PLAIN);
    }
  }
});
