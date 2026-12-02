import { expect, test } from "bun:test";

import type { Panel } from "@blossom/javascript";

import { Host, type Scope } from "./host";

const SECONDS = Date.UTC(2026, 11, 2, 18, 14) / 1000;
const HERE = -3 * 60 * 60;
const PLAIN = /^[\x20-\x7e]+$/;

function at(date: string, more: Scope = {}): Scope {
  return { seconds: SECONDS, offsetSeconds: HERE, ...more, settings: { date, ...more.settings } };
}

function counted(date: string, more: Scope = {}): string {
  return new Host().indicator(at(date, more)).value;
}

function texts(answer: unknown): string[] {
  if (typeof answer === "string") {
    return [answer];
  }
  if (typeof answer === "object" && answer !== null) {
    return Object.values(answer).flatMap(texts);
  }
  return [];
}

function expectPlain(panel: Panel): void {
  for (const text of texts(panel)) {
    expect(text).toMatch(PLAIN);
    expect(text.length).toBeLessThanOrEqual(128);
  }
}

test("it asks for nothing and declares two settings", () => {
  expect(new Host().describe()).toEqual({
    contractVersion: 1,
    displayName: "Countdown",
    contributions: { indicator: true, panel: true },
    settings: [
      {
        key: "name",
        title: "Name",
        help: "What happens on that date, such as Launch",
        default: "Launch",
      },
      {
        key: "date",
        title: "Date",
        help: "As 2026-12-20 or 2026-12-20T15:00, in the local time of the Mac unless it ends in Z or +01:00",
        default: "",
      },
    ],
  });
});

test("without a date it says so calmly and reaches nothing", () => {
  const countdown = new Host();

  expect(countdown.indicator(at(""))).toEqual({ label: "Launch", value: "No date set" });
  expect(countdown.panel(at(""))).toEqual({
    title: "Launch",
    subtitle: "Write it as 2026-12-20 or 2026-12-20T15:00 in its settings",
    blocks: [{ block: "chips", chips: [{ label: "No date set" }] }],
  });
  expect(countdown.reached).toEqual([]);
});

test("a date ahead counts the days of the calendar of the Mac", () => {
  const countdown = new Host();

  expect(countdown.indicator(at("2026-12-20"))).toEqual({
    label: "Launch",
    value: "in 18 days",
  });
  expect(countdown.panel(at("2026-12-20"))).toEqual({
    title: "Launch",
    subtitle: "Launch in 18 days",
    blocks: [
      {
        block: "rows",
        rows: [
          {
            title: "Sunday 20 December 2026",
            subtitle: "From the start of the day, local time of this Mac, UTC-3",
            value: "Ahead",
            status: "pending",
          },
          { title: "Left", value: "17 days, 8 hours, 46 minutes" },
        ],
      },
    ],
  });
  expect(countdown.reached).toEqual([]);
});

test("the last day is counted in hours and minutes, never in seconds", () => {
  expect(counted("2026-12-03T10:30")).toBe("in 19 h 16 min");
  expect(counted("2026-12-03")).toBe("in 8 h 46 min");
  expect(counted("2026-12-02T16:14")).toBe("in 1 h");
  expect(counted("2026-12-02T15:15", { seconds: SECONDS + 30 })).toBe("in 1 min");
  expect(counted("2026-12-03T15:13")).toBe("in 23 h 59 min");
  expect(counted("2026-12-03T15:14")).toBe("in 1 day");
});

test("a date reached says how long ago, and today for a day without a time", () => {
  expect(counted("2026-12-02")).toBe("is today");
  expect(counted("2026-12-02T15:14")).toBe("is now");
  expect(counted("2026-12-02T15:13")).toBe("was 1 min ago");
  expect(counted("2026-12-02T12:00")).toBe("was 3 h 14 min ago");
  expect(counted("2026-12-01")).toBe("was 1 day ago");
  expect(counted("2026-11-30")).toBe("was 2 days ago");

  const panel = new Host().panel(at("2026-11-30", { settings: { name: "Launch" } }));
  expect(panel.subtitle).toBe("Launch was 2 days ago");
  expect(panel.blocks).toEqual([
    {
      block: "rows",
      rows: [
        {
          title: "Monday 30 November 2026",
          subtitle: "From the start of the day, local time of this Mac, UTC-3",
          value: "Reached",
          status: "completed",
        },
        { title: "Since", value: "2 days, 15 hours, 14 minutes" },
      ],
    },
  ]);
  const now = new Host().panel(at("2026-12-02T15:14"));
  expect(now.blocks?.[0]).toMatchObject({ rows: [{}, { value: "less than a minute" }] });
});

test("a time with a zone is read in that zone, and the panel says so", () => {
  const countdown = new Host();

  expect(counted("2026-12-02T18:14Z")).toBe("is now");
  expect(counted("2026-12-02T23:44+05:30")).toBe("is now");
  expect(counted("2026-12-02 13:13:59-05:00")).toBe("is now");
  expect(counted("2026-12-20t15:00z")).toBe("in 18 days");
  const rows = countdown.panel(at("2026-12-20T15:00+05:30")).blocks?.[0];
  expect(rows).toMatchObject({
    rows: [
      { title: "Sunday 20 December 2026, 15:00", subtitle: "UTC+5:30, as written" },
      { title: "Left", value: "17 days, 15 hours, 16 minutes" },
    ],
  });
  const local = countdown.panel(at("2026-12-20T15:00")).blocks?.[0];
  expect(local).toMatchObject({
    rows: [{ subtitle: "In the local time of this Mac, UTC-3" }, { title: "Left" }],
  });
});

test("a change of the offset of the Mac moves a local date with it", () => {
  expect(counted("2026-12-02T18:00", { offsetSeconds: HERE })).toBe("in 2 h 46 min");
  expect(counted("2026-12-02T18:00", { offsetSeconds: HERE + 60 * 60 })).toBe("in 1 h 46 min");
  expect(counted("2026-12-02T18:00Z", { offsetSeconds: HERE + 60 * 60 })).toBe("was 14 min ago");
});

test("an impossible or unreadable date says so, made plain, and never fails", () => {
  const dates = [
    "2026-02-30",
    "2026-02-29",
    "2100-02-29",
    "2026-13-01",
    "2026-00-10",
    "2026-12-00",
    "2026-12-20T24:00",
    "2026-12-20T15:60",
    "2026-12-20T15:00:60",
    "2026-12-20T15:00+15:00",
    "2026-12-20T15:00+01:60",
    "2026-12-20Z",
    "0999-01-01",
    "20-12-2026",
    "2026-1-5",
    "tomorrow",
    "‮2026-12-20",
    "2026-12-20\u0000",
    "9".repeat(256),
    "-1",
    "1e308",
  ];
  for (const date of dates) {
    const countdown = new Host();
    expect(countdown.indicator(at(date))).toEqual({ label: "Launch", value: "Date unreadable" });
    const panel = countdown.panel(at(date));
    expect(panel.subtitle).toBe("Write it as 2026-12-20 or 2026-12-20T15:00 in its settings");
    expectPlain(panel);
  }
  const chips = new Host().panel(at("‮2026-02-30\u0007 ")).blocks;
  expect(chips).toEqual([{ block: "chips", chips: [{ label: "Not a date: 2026-02-30" }] }]);
  const long = new Host().panel(at("9".repeat(256))).blocks;
  expect(long).toEqual([{ block: "chips", chips: [{ label: `Not a date: ${"9".repeat(32)}` }] }]);
});

test("leap days that exist are read", () => {
  expect(counted("2028-02-29")).toBe("in 454 days");
  expect(counted("2000-02-29")).toBe("was 9773 days ago");
});

test("a name that hides, reorders or runs long is made plain and cut", () => {
  const name = `‮La\u0000unch 🚀 Café ${"L".repeat(300)}`;
  const countdown = new Host();
  const scope = at("2026-12-20", { settings: { name } });

  expect(countdown.indicator(scope)).toEqual({
    label: `La unch Cafe ${"L".repeat(19)}`,
    value: "in 18 days",
  });
  const panel = countdown.panel(scope);
  expect(panel.title).toBe(`La unch Cafe ${"L".repeat(51)}`);
  expectPlain(panel);
  const hidden = at("2026-12-20", { settings: { name: "​⁦" } });
  expect(new Host().indicator(hidden)).toEqual({ label: "Countdown", value: "in 18 days" });
});

test("the edges of time leave it answering plainly", () => {
  const cases: [string, Scope, string][] = [
    ["9999-12-31T23:59", {}, "in 2912107 days"],
    ["1000-01-01", {}, "was 375074 days ago"],
    ["2026-12-20", { seconds: 0, offsetSeconds: 14 * 60 * 60 }, "in 20807 days"],
    ["1970-01-01", { seconds: 0, offsetSeconds: -12 * 60 * 60 }, "in 12 h"],
    ["2026-12-20", { seconds: Date.UTC(2100, 0, 1) / 1000 }, "was 26674 days ago"],
  ];
  for (const [date, scope, expected] of cases) {
    expect(counted(date, scope)).toBe(expected);
    expectPlain(new Host().panel(at(date, scope)));
  }
});

test("without the clock of the Mac it shows no count", () => {
  const countdown = new Host();
  const scope = at("2026-12-20", { isClockBroken: true });

  expect(countdown.indicator(scope)).toEqual({ label: "Launch", value: "Clock unavailable" });
  expect(countdown.panel(scope).blocks).toEqual([
    { block: "chips", chips: [{ label: "Clock unavailable" }] },
  ]);
});
