import { type Setting, settings } from "@blossom/javascript";

const FOCUS_KEY = "focus";
const BREAK_KEY = "break";
const LONG_KEY = "long";
const CONTINUES_KEY = "continues";
const DEFAULT_FOCUS = 25;
const DEFAULT_BREAK = 5;
const DEFAULT_LONG = 15;
const DEFAULT_CONTINUES = "yes";
const MINUTES = /^[0-9]{1,3}$/;
const SECONDS_IN_A_MINUTE = 60;

export const LONGEST_FOCUS = 240;
export const LONGEST_BREAK = 60;
export const LONGEST_LONG_BREAK = 120;

export const SETTINGS: Setting[] = [
  {
    key: FOCUS_KEY,
    title: "Focus minutes",
    help: `A whole number from 1 to ${LONGEST_FOCUS}`,
    default: String(DEFAULT_FOCUS),
  },
  {
    key: BREAK_KEY,
    title: "Break minutes",
    help: `A whole number from 1 to ${LONGEST_BREAK}`,
    default: String(DEFAULT_BREAK),
  },
  {
    key: LONG_KEY,
    title: "Long break minutes",
    help: `After every fourth focus, a whole number from 1 to ${LONGEST_LONG_BREAK}`,
    default: String(DEFAULT_LONG),
  },
  {
    key: CONTINUES_KEY,
    title: "Start the next by itself",
    help: "yes to go on to the next focus or break when one ends, no to wait for Start",
    default: DEFAULT_CONTINUES,
  },
];

export interface Choice {
  focus: number;
  break: number;
  long: number;
  continues: boolean;
  notes: string[];
}

export function chosen(): Choice {
  const reply = settings.values();
  const values = "answered" in reply ? reply.answered : {};
  const notes: string[] = [];
  return {
    focus: minutes(values[FOCUS_KEY], DEFAULT_FOCUS, LONGEST_FOCUS, "Focus", notes),
    break: minutes(values[BREAK_KEY], DEFAULT_BREAK, LONGEST_BREAK, "Break", notes),
    long: minutes(values[LONG_KEY], DEFAULT_LONG, LONGEST_LONG_BREAK, "Long break", notes),
    continues: continuing(values[CONTINUES_KEY], notes),
    notes,
  };
}

function minutes(
  value: string | undefined,
  fallback: number,
  longest: number,
  name: string,
  notes: string[],
): number {
  const written = (value ?? String(fallback)).trim();
  const read = MINUTES.test(written) ? Number(written) : 0;
  if (read >= 1 && read <= longest) {
    return read * SECONDS_IN_A_MINUTE;
  }
  notes.push(`${name} minutes are 1 to ${longest}, so ${fallback} is used`);
  return fallback * SECONDS_IN_A_MINUTE;
}

function continuing(value: string | undefined, notes: string[]): boolean {
  const written = (value ?? DEFAULT_CONTINUES).trim().toLowerCase();
  if (written === "yes" || written === "no") {
    return written === "yes";
  }
  notes.push(`Start the next by itself is yes or no, so ${DEFAULT_CONTINUES} is used`);
  return true;
}
