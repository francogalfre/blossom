import type { Target } from "./target";

const SECONDS_IN_MINUTE = 60;
const MINUTES_IN_HOUR = 60;
const MINUTES_IN_DAY = 24 * 60;
const SECONDS_IN_DAY = 24 * 60 * 60;
const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

export interface Moment {
  seconds: number;
  hereSeconds: number;
}

export function relative(written: Target, targetSeconds: number, now: Moment): string {
  const left = targetSeconds - now.seconds;
  const days = dayOf(targetSeconds + now.hereSeconds) - dayOf(now.seconds + now.hereSeconds);
  if (left > 0) {
    return left < SECONDS_IN_DAY
      ? `in ${clock(Math.ceil(left / SECONDS_IN_MINUTE))}`
      : `in ${counted(days, "day")}`;
  }
  if (!written.hasTime && days === 0) {
    return "is today";
  }
  const since = -left;
  if (since < SECONDS_IN_MINUTE) {
    return "is now";
  }
  return since < SECONDS_IN_DAY
    ? `was ${clock(Math.floor(since / SECONDS_IN_MINUTE))} ago`
    : `was ${counted(-days, "day")} ago`;
}

export function detailed(targetSeconds: number, now: Moment): string {
  const left = targetSeconds - now.seconds;
  const minutes =
    left > 0 ? Math.ceil(left / SECONDS_IN_MINUTE) : Math.floor(-left / SECONDS_IN_MINUTE);
  if (minutes === 0) {
    return "less than a minute";
  }
  const parts = [
    counted(Math.floor(minutes / MINUTES_IN_DAY), "day"),
    counted(Math.floor((minutes % MINUTES_IN_DAY) / MINUTES_IN_HOUR), "hour"),
    counted(minutes % MINUTES_IN_HOUR, "minute"),
  ].filter((part) => !part.startsWith("0 "));
  return parts.join(", ");
}

export function spelled(written: Target): string {
  const weekday = new Date(Date.UTC(written.year, written.month - 1, written.day)).getUTCDay();
  const date = `${WEEKDAYS[weekday] ?? ""} ${written.day} ${MONTHS[written.month - 1] ?? ""} ${written.year}`;
  return written.hasTime ? `${date}, ${padded(written.hour)}:${padded(written.minute)}` : date;
}

export function universal(offsetSeconds: number): string {
  const minutes = Math.round(offsetSeconds / SECONDS_IN_MINUTE);
  if (minutes === 0) {
    return "UTC";
  }
  const hours = Math.floor(Math.abs(minutes) / MINUTES_IN_HOUR);
  const rest = Math.abs(minutes) % MINUTES_IN_HOUR;
  const sign = minutes > 0 ? "+" : "-";
  return rest === 0 ? `UTC${sign}${hours}` : `UTC${sign}${hours}:${padded(rest)}`;
}

function clock(minutes: number): string {
  const hours = Math.floor(minutes / MINUTES_IN_HOUR);
  const rest = minutes % MINUTES_IN_HOUR;
  if (hours === 0) {
    return `${rest} min`;
  }
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}

function counted(count: number, unit: string): string {
  return `${count} ${count === 1 ? unit : `${unit}s`}`;
}

function dayOf(seconds: number): number {
  return Math.floor(seconds / SECONDS_IN_DAY);
}

function padded(value: number): string {
  return String(value).padStart(2, "0");
}
