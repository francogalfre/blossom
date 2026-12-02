import {
  CONTRACT_VERSION,
  IndicatorLimits,
  type Indicator,
  type Panel,
  type Plugin,
  type Setting,
  StageStatus,
  clock,
  settings,
} from "@blossom/javascript";

import { plain } from "./plain";
import { type Moment, detailed, relative, spelled, universal } from "./span";
import { type Target, secondsOf, target } from "./target";

const NAME = "Countdown";
const NAME_KEY = "name";
const DATE_KEY = "date";
const DEFAULT_NAME = "Launch";
const SHOWN_DATE_LENGTH = 32;
const TITLE_LENGTH = 64;
const NO_DATE = "No date set";
const UNREADABLE_DATE = "Date unreadable";
const NO_CLOCK = "Clock unavailable";
const FORMAT = "Write it as 2026-12-20 or 2026-12-20T15:00 in its settings";

const SETTINGS: Setting[] = [
  {
    key: NAME_KEY,
    title: "Name",
    help: "What happens on that date, such as Launch",
    default: DEFAULT_NAME,
  },
  {
    key: DATE_KEY,
    title: "Date",
    help: "As 2026-12-20 or 2026-12-20T15:00, in the local time of the Mac unless it ends in Z or +01:00",
    default: "",
  },
];

type Reading =
  | { kind: "counted"; written: Target; seconds: number; now: Moment }
  | { kind: "empty" }
  | { kind: "unreadable"; typed: string }
  | { kind: "clockless" };

interface Chosen {
  name: string;
  reading: Reading;
}

export function countdown(): Plugin {
  return {
    describe: () => ({
      contractVersion: CONTRACT_VERSION,
      displayName: NAME,
      contributions: { indicator: true, panel: true },
      settings: SETTINGS,
    }),
    indicator: indicated,
    panel: paneled,
  };
}

function indicated(): Indicator {
  const { name, reading } = chosen();
  const label = plain(name, IndicatorLimits.maximumLabelLength) ?? NAME;
  switch (reading.kind) {
    case "counted":
      return { label, value: relative(reading.written, reading.seconds, reading.now) };
    case "empty":
      return { label, value: NO_DATE };
    case "unreadable":
      return { label, value: UNREADABLE_DATE };
    case "clockless":
      return { label, value: NO_CLOCK };
  }
}

function paneled(): Panel {
  const { name, reading } = chosen();
  const title = plain(name, TITLE_LENGTH) ?? NAME;
  switch (reading.kind) {
    case "counted": {
      const { written, seconds, now } = reading;
      const isAhead = seconds > now.seconds;
      return {
        title,
        subtitle: `${title} ${relative(written, seconds, now)}`,
        blocks: [
          {
            block: "rows",
            rows: [
              {
                title: spelled(written),
                subtitle: zoneOf(written, now),
                value: isAhead ? "Ahead" : "Reached",
                status: isAhead ? StageStatus.pending : StageStatus.completed,
              },
              { title: isAhead ? "Left" : "Since", value: detailed(seconds, now) },
            ],
          },
        ],
      };
    }
    case "empty":
      return {
        title,
        subtitle: FORMAT,
        blocks: [{ block: "chips", chips: [{ label: NO_DATE }] }],
      };
    case "unreadable":
      return {
        title,
        subtitle: FORMAT,
        blocks: [
          {
            block: "chips",
            chips: [
              { label: `Not a date: ${plain(reading.typed, SHOWN_DATE_LENGTH) ?? "an entry"}` },
            ],
          },
        ],
      };
    case "clockless":
      return {
        title,
        subtitle: "The clock of the Mac could not be read",
        blocks: [{ block: "chips", chips: [{ label: NO_CLOCK }] }],
      };
  }
}

function chosen(): Chosen {
  const reply = settings.values();
  const values = "answered" in reply ? reply.answered : {};
  const name = values[NAME_KEY] ?? DEFAULT_NAME;
  const typed = (values[DATE_KEY] ?? "").trim();
  if (typed.length === 0) {
    return { name, reading: { kind: "empty" } };
  }
  const written = target(typed);
  if (written === null) {
    return { name, reading: { kind: "unreadable", typed } };
  }
  const answer = clock.now();
  if (!("answered" in answer)) {
    return { name, reading: { kind: "clockless" } };
  }
  const now = { seconds: answer.answered.seconds, hereSeconds: answer.answered.offsetSeconds };
  return {
    name,
    reading: { kind: "counted", written, seconds: secondsOf(written, now.hereSeconds), now },
  };
}

function zoneOf(written: Target, now: Moment): string {
  if (written.offsetSeconds !== null) {
    return `${universal(written.offsetSeconds)}, as written`;
  }
  const local = `local time of this Mac, ${universal(now.hereSeconds)}`;
  return written.hasTime ? `In the ${local}` : `From the start of the day, ${local}`;
}
