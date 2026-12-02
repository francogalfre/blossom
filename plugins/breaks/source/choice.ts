import { type Setting, settings } from "@blossom/javascript";

const INTERVAL_KEY = "interval";
const HOURS_KEY = "hours";
const DEFAULT_INTERVAL = 50;
const LONGEST_INTERVAL = 240;
const DEFAULT_HOURS = "09:00-18:00";
const MINUTES = /^[0-9]{1,3}$/;
const HOURS = /^([01][0-9]|2[0-3]):([0-5][0-9])-([01][0-9]|2[0-3]):([0-5][0-9])$/;
const SECONDS_IN_A_MINUTE = 60;
const MINUTES_IN_AN_HOUR = 60;

export const SETTINGS: Setting[] = [
  {
    key: INTERVAL_KEY,
    title: "Minutes between breaks",
    help: `A whole number from 1 to ${LONGEST_INTERVAL}`,
    default: String(DEFAULT_INTERVAL),
  },
  {
    key: HOURS_KEY,
    title: "Working hours",
    help: "From and to in the local time of the Mac, as 09:00-18:00; no alert outside them",
    default: DEFAULT_HOURS,
  },
];

export interface Choice {
  interval: number;
  opens: number;
  closes: number;
  hours: string;
  notes: string[];
}

export function chosen(): Choice {
  const reply = settings.values();
  const values = "answered" in reply ? reply.answered : {};
  const notes: string[] = [];
  const interval = intervalOf(values[INTERVAL_KEY], notes);
  const written = (values[HOURS_KEY] ?? DEFAULT_HOURS).trim();
  const read = hoursOf(written);
  if (read === null) {
    notes.push(`Working hours are written as 09:00-18:00, so ${DEFAULT_HOURS} is used`);
  }
  const [opens, closes] = read ?? hoursOf(DEFAULT_HOURS) ?? [0, 0];
  return {
    interval,
    opens,
    closes,
    hours: read === null ? DEFAULT_HOURS : written,
    notes,
  };
}

function intervalOf(value: string | undefined, notes: string[]): number {
  const written = (value ?? String(DEFAULT_INTERVAL)).trim();
  const read = MINUTES.test(written) ? Number(written) : 0;
  if (read >= 1 && read <= LONGEST_INTERVAL) {
    return read * SECONDS_IN_A_MINUTE;
  }
  notes.push(`Minutes between breaks are 1 to ${LONGEST_INTERVAL}, so ${DEFAULT_INTERVAL} is used`);
  return DEFAULT_INTERVAL * SECONDS_IN_A_MINUTE;
}

function hoursOf(written: string): [number, number] | null {
  const parts = HOURS.exec(written);
  if (parts === null) {
    return null;
  }
  const [, openingHour, openingMinute, closingHour, closingMinute] = parts.map(Number);
  const opens =
    ((openingHour ?? 0) * MINUTES_IN_AN_HOUR + (openingMinute ?? 0)) * SECONDS_IN_A_MINUTE;
  const closes =
    ((closingHour ?? 0) * MINUTES_IN_AN_HOUR + (closingMinute ?? 0)) * SECONDS_IN_A_MINUTE;
  return opens < closes ? [opens, closes] : null;
}
