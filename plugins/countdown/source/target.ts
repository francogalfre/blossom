const WRITTEN =
  /^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2}))?(Z|[+-]\d{2}:\d{2})?)?$/i;
const EARLIEST_YEAR = 1000;
const LAST_HOUR = 23;
const LAST_MINUTE = 59;
const LARGEST_OFFSET_HOURS = 14;
const SECONDS_IN_MINUTE = 60;
const SECONDS_IN_HOUR = 60 * 60;
const MILLISECONDS_IN_SECOND = 1000;
const DAYS_IN_MONTHS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const FEBRUARY = 2;

export interface Target {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
  second: number;
  hasTime: boolean;
  offsetSeconds: number | null;
}

export function target(value: string): Target | null {
  const match = WRITTEN.exec(value.trim());
  if (match === null) {
    return null;
  }
  const [, year = "", month = "", day = "", hour, minute, second, zone] = match;
  const offsetSeconds = zone === undefined ? null : offsetOf(zone);
  if (offsetSeconds === undefined) {
    return null;
  }
  const written: Target = {
    year: Number(year),
    month: Number(month),
    day: Number(day),
    hour: Number(hour ?? 0),
    minute: Number(minute ?? 0),
    second: Number(second ?? 0),
    hasTime: hour !== undefined,
    offsetSeconds,
  };
  return isPossible(written) ? written : null;
}

export function secondsOf(written: Target, hereSeconds: number): number {
  const universal =
    Date.UTC(
      written.year,
      written.month - 1,
      written.day,
      written.hour,
      written.minute,
      written.second,
    ) / MILLISECONDS_IN_SECOND;
  return universal - (written.offsetSeconds ?? hereSeconds);
}

function offsetOf(zone: string): number | undefined {
  if (zone.toUpperCase() === "Z") {
    return 0;
  }
  const sign = zone.startsWith("-") ? -1 : 1;
  const hours = Number(zone.slice(1, 3));
  const minutes = Number(zone.slice(4, 6));
  if (hours > LARGEST_OFFSET_HOURS || minutes > LAST_MINUTE) {
    return undefined;
  }
  return sign * (hours * SECONDS_IN_HOUR + minutes * SECONDS_IN_MINUTE);
}

function isPossible(written: Target): boolean {
  const largestOffset = LARGEST_OFFSET_HOURS * SECONDS_IN_HOUR;
  return (
    written.year >= EARLIEST_YEAR &&
    written.month >= 1 &&
    written.month <= DAYS_IN_MONTHS.length &&
    written.day >= 1 &&
    written.day <= daysIn(written.year, written.month) &&
    written.hour <= LAST_HOUR &&
    written.minute <= LAST_MINUTE &&
    written.second <= LAST_MINUTE &&
    Math.abs(written.offsetSeconds ?? 0) <= largestOffset
  );
}

function daysIn(year: number, month: number): number {
  const isLeap = (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
  return month === FEBRUARY && isLeap ? 29 : (DAYS_IN_MONTHS[month - 1] ?? 0);
}
