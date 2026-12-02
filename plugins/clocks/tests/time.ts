import { expect, test } from "bun:test";

import { clockAt, dayShift, daysApart, difference, universal } from "../source/time";

const HOUR = 60 * 60;
const MINUTE = 60;
const LATE = Date.UTC(2026, 11, 2, 23, 30) / 1000;

test("a clock is hours and minutes of a day, also before 1970 in local time", () => {
  expect(clockAt(LATE, 0)).toBe("23:30");
  expect(clockAt(LATE, HOUR)).toBe("00:30");
  expect(clockAt(LATE, 5 * HOUR + 45 * MINUTE)).toBe("05:15");
  expect(clockAt(0, -3 * HOUR)).toBe("21:00");
  expect(clockAt(59, 0)).toBe("00:00");
});

test("the day apart is counted between the two calendars, up to two days", () => {
  expect(daysApart(LATE, HOUR, 0)).toBe(1);
  expect(daysApart(LATE, 0, HOUR)).toBe(-1);
  expect(daysApart(LATE, -10 * HOUR, -3 * HOUR)).toBe(0);
  expect(daysApart(Date.UTC(2026, 11, 2, 11) / 1000, 14 * HOUR, -12 * HOUR)).toBe(2);
  expect(daysApart(0, 0, -3 * HOUR)).toBe(1);
});

test("a shift of days is said with its sign, and nothing for the same day", () => {
  expect(dayShift(0)).toBeNull();
  expect(dayShift(1)).toBe("+1 day");
  expect(dayShift(-1)).toBe("-1 day");
  expect(dayShift(2)).toBe("+2 days");
});

test("the difference is said in hours and minutes, ahead or behind", () => {
  expect(difference(0, 0)).toBe("same time as here");
  expect(difference(9 * HOUR, -3 * HOUR)).toBe("12 hours ahead");
  expect(difference(-5 * HOUR, -3 * HOUR)).toBe("2 hours behind");
  expect(difference(HOUR, 0)).toBe("1 hour ahead");
  expect(difference(5 * HOUR + 45 * MINUTE, 0)).toBe("5 hours 45 minutes ahead");
  expect(difference(0, 30 * MINUTE)).toBe("30 minutes behind");
  expect(difference(-MINUTE, 0)).toBe("1 minute behind");
});

test("an offset from UTC is written with its sign and its minutes when it has them", () => {
  expect(universal(0)).toBe("UTC");
  expect(universal(9 * HOUR)).toBe("UTC+9");
  expect(universal(-3 * HOUR)).toBe("UTC-3");
  expect(universal(5 * HOUR + 30 * MINUTE)).toBe("UTC+5:30");
  expect(universal(-(9 * HOUR + 30 * MINUTE))).toBe("UTC-9:30");
});
