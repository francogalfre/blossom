import { expect, test } from "bun:test";

import type { Panel } from "@blossom/javascript";

import { Host } from "./host";

const FOCUS = 25 * 60;
const BREAK = 5 * 60;
const PLAIN = /^[\x20-\x7e]+$/;

function chips(panel: Panel): string[] {
  return (panel.blocks ?? []).flatMap((block) =>
    block.block === "chips" ? block.chips.map((chip) => chip.label) : [],
  );
}

function rows(panel: Panel): Record<string, string | null | undefined> {
  return Object.fromEntries(
    (panel.blocks ?? []).flatMap((block) =>
      block.block === "rows" ? block.rows.map((row) => [row.title, row.value]) : [],
    ),
  );
}

function buttons(panel: Panel): string[] {
  return (panel.blocks ?? []).flatMap((block) =>
    block.block === "buttons" ? block.buttons.map((button) => button.commandId) : [],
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
    displayName: "Focus",
    contributions: {
      indicator: true,
      panel: true,
      commands: [
        { commandId: "start", title: "Start" },
        { commandId: "pause", title: "Pause" },
        { commandId: "resume", title: "Resume" },
        { commandId: "reset", title: "Reset" },
        { commandId: "skip", title: "Skip to the next" },
      ],
    },
    permissions: { alerts: true },
  });
});

test("a focus counts down to its end and the alarm is set there", () => {
  const host = new Host();
  expect(host.indicator()).toEqual({ label: "Focus", value: "Ready" });

  host.command("start");

  expect(host.indicator()).toEqual({
    label: "Focus",
    value: "Ending",
    timer: { until: host.seconds + FOCUS },
  });
  expect(host.alarm).toBe(host.seconds + FOCUS);
});

test("at its end it alerts, counts the pomodoro and starts the break", () => {
  const host = new Host();
  host.command("start");
  const end = host.seconds + FOCUS;
  host.pass(FOCUS);

  expect(host.wake()).toEqual({ title: "Focus is over.", detail: "Take 5 minutes." });
  expect(host.indicator()).toEqual({
    label: "Break",
    value: "Ending",
    timer: { until: end + BREAK },
  });
  expect(host.alarm).toBe(end + BREAK);
  expect(rows(host.panel())["Today"]).toBe("1 pomodoro");
  expect(host.wake()).toBeNull();

  host.pass(BREAK);
  expect(host.wake()).toEqual({ title: "Break is over.", detail: "Back to focus." });
  expect(host.indicator().label).toBe("Focus");
});

test("with the next waiting for Start it stops, says so and clears its alarm", () => {
  const host = new Host();
  host.settings = { continues: "no" };
  host.command("start");
  host.pass(FOCUS + 5);

  expect(host.wake()).toEqual({
    title: "Focus is over.",
    detail: "Take 5 minutes. Start it when you are ready.",
  });
  expect(host.indicator()).toEqual({ label: "Break", value: "Waiting to start" });
  expect(host.alarm).toBeNull();
  expect(buttons(host.panel())).toEqual(["start", "skip", "reset"]);

  host.command("start");
  expect(host.indicator().timer).toEqual({ until: host.seconds + BREAK });
});

test("every fourth focus is followed by the long break", () => {
  const host = new Host();
  host.command("start");
  const phases: string[] = [];
  for (let segment = 0; segment < 8; segment += 1) {
    const timer = host.indicator().timer;
    if (timer === undefined || timer === null || !("until" in timer)) {
      throw new Error("no timer");
    }
    host.seconds = timer.until;
    host.wake();
    phases.push(host.indicator().label);
  }

  expect(phases).toEqual([
    "Break",
    "Focus",
    "Break",
    "Focus",
    "Break",
    "Focus",
    "Long break",
    "Focus",
  ]);
  expect(rows(host.panel())["Today"]).toBe("4 pomodoros");
});

test("a pause keeps what was left, and a short rest still asks for an alarm the host allows", () => {
  const host = new Host();
  host.command("start");
  host.pass(FOCUS - 10);
  host.command("pause");

  expect(host.indicator()).toEqual({ label: "Focus", value: "Paused 00:10" });
  expect(host.alarm).toBeNull();

  host.pass(3600);
  host.command("resume");

  expect(host.indicator().timer).toEqual({ until: host.seconds + 10 });
  expect(host.alarm).toBe(host.seconds + 60);
});

test("skip goes to the break and back, and reset starts again", () => {
  const host = new Host();
  host.command("skip");
  expect(host.indicator().label).toBe("Break");
  host.command("skip");
  expect(host.indicator().label).toBe("Focus");
  host.command("reset");
  expect(host.indicator()).toEqual({ label: "Focus", value: "Ready" });
  expect(host.alarm).toBeNull();
});

test("what it keeps outlives a restart, and an end that passed meanwhile is said once", () => {
  const before = new Host();
  before.command("start");
  const kept = before.kept;
  const after = new Host();
  after.kept = kept;
  after.seconds = before.seconds;

  expect(after.indicator()).toEqual(before.indicator());

  after.pass(FOCUS + BREAK + 60);
  expect(after.wake()).toEqual({
    title: "Focus is over.",
    detail: "Take 5 minutes. Start it when you are ready.",
  });
  expect(after.indicator()).toEqual({ label: "Break", value: "Waiting to start" });
  expect(after.wake()).toBeNull();
});

test("a text it did not keep, or kept broken, starts it again without failing", () => {
  for (const kept of [
    "garbage",
    "{",
    "[]",
    "null",
    "x".repeat(4096),
    '{"phase":42,"mode":"running"}',
    '{"phase":"focus","mode":"running","end":1e300,"left":0,"cycle":0,"day":0,"count":0,"ended":null}',
    '{"phase":"focus","mode":"running","end":9999999999,"left":0,"cycle":0,"day":0,"count":0,"ended":null}',
    '{"phase":"focus","mode":"paused","end":0,"left":0,"cycle":9,"day":0,"count":0,"ended":null}',
  ]) {
    const host = new Host();
    host.kept = kept;
    expect(host.indicator()).toEqual({ label: "Focus", value: "Ready" });
    expect(host.wake()).toBeNull();
    for (const text of texts(host.panel())) {
      expect(text).toMatch(PLAIN);
    }
  }
});

test("without alerts the timer still runs and it says what it misses", () => {
  const host = new Host();
  host.isAlerting = false;

  expect(host.indicator()).toEqual({ label: "Focus", value: "Alerts off" });
  const panel = host.command("start");

  expect(host.indicator().timer).toEqual({ until: host.seconds + FOCUS });
  expect(chips(panel)).toContain(
    "Alerts are off, so it cannot tell you when a focus or a break ends",
  );
});

test("the pomodoros of the day start again on the next local day", () => {
  const host = new Host();
  host.offsetSeconds = -3 * 3600;
  host.command("start");
  host.pass(FOCUS);
  host.wake();
  expect(rows(host.panel())["Today"]).toBe("1 pomodoro");

  host.command("reset");
  host.pass(86_400);
  expect(rows(host.panel())["Today"]).toBe("0 pomodoros");
});

test("a setting out of its range falls back to its default and says so", () => {
  const host = new Host();
  host.settings = { focus: "0", break: "five", long: "500", continues: "maybe" };
  const panel = host.panel();

  expect(panel.subtitle).toBe("Start a focus of 25 minutes");
  expect(chips(panel)).toEqual([
    "Focus minutes are 1 to 240, so 25 is used",
    "Break minutes are 1 to 60, so 5 is used",
    "Long break minutes are 1 to 120, so 15 is used",
    "Start the next by itself is yes or no, so yes is used",
  ]);
});
