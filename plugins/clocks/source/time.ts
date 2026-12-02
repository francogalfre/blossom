const SECONDS_IN_MINUTE = 60;
const MINUTES_IN_HOUR = 60;
const SECONDS_IN_DAY = 24 * 60 * 60;

export function clockAt(seconds: number, offsetSeconds: number): string {
  const minutes = Math.floor(
    remainder(seconds + offsetSeconds, SECONDS_IN_DAY) / SECONDS_IN_MINUTE,
  );
  return `${padded(Math.floor(minutes / MINUTES_IN_HOUR))}:${padded(minutes % MINUTES_IN_HOUR)}`;
}

export function daysApart(seconds: number, offsetSeconds: number, hereSeconds: number): number {
  return dayOf(seconds + offsetSeconds) - dayOf(seconds + hereSeconds);
}

export function dayShift(days: number): string | null {
  if (days === 0) {
    return null;
  }
  const sign = days > 0 ? "+" : "-";
  const count = Math.abs(days);
  return `${sign}${count} ${count === 1 ? "day" : "days"}`;
}

export function difference(offsetSeconds: number, hereSeconds: number): string {
  const minutes = Math.round((offsetSeconds - hereSeconds) / SECONDS_IN_MINUTE);
  if (minutes === 0) {
    return "same time as here";
  }
  const hours = Math.floor(Math.abs(minutes) / MINUTES_IN_HOUR);
  const rest = Math.abs(minutes) % MINUTES_IN_HOUR;
  const parts = [
    ...(hours > 0 ? [counted(hours, "hour")] : []),
    ...(rest > 0 ? [counted(rest, "minute")] : []),
  ];
  return `${parts.join(" ")} ${minutes > 0 ? "ahead" : "behind"}`;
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

function counted(count: number, unit: string): string {
  return `${count} ${count === 1 ? unit : `${unit}s`}`;
}

function dayOf(seconds: number): number {
  return Math.floor(seconds / SECONDS_IN_DAY);
}

function remainder(value: number, divisor: number): number {
  return ((value % divisor) + divisor) % divisor;
}

function padded(value: number): string {
  return String(value).padStart(2, "0");
}
