import {
  type Block,
  CONTRACT_VERSION,
  type Indicator,
  type Panel,
  type Plugin,
  type Row,
  clock,
} from "@blossom/javascript";

import type { Failure } from "./answer";
import { type City, MAXIMUM_CITY_LENGTH, SETTINGS, type Unit, chosen } from "./choice";
import { type Day, FORECAST_HOST, type Reading, forecast } from "./forecast";
import { GEOCODING_HOST, type Located, located } from "./place";
import { plain } from "./plain";

const NAME = "Weather";
const ATTRIBUTION_HOST = "open-meteo.com";
const ATTRIBUTION = "Weather data by Open-Meteo.com";
const PLACES = "Location data by GeoNames";
const FRESH_SECONDS = 10 * 60;
const FAILED_SECONDS = 5 * 60;
const LIMITED_SECONDS = 15 * 60;
const NO_READING = "No reading";
const UNKNOWN = "Unknown conditions";
const DEGREES = "°";

type Unnamed = Exclude<City, { kind: "named" }>["kind"];

type Outcome =
  | { kind: "read"; title: string; reading: Reading }
  | { kind: "notFound"; city: string }
  | Failure;

interface Remembered {
  key: string;
  seconds: number;
  outcome: Outcome;
}

export function weather(): Plugin {
  let place: { city: string; located: Located } | null = null;
  let remembered: Remembered | null = null;

  function placed(city: string): Located {
    if (place?.city === city) {
      return place.located;
    }
    const found = located(city);
    place = found.kind === "found" || found.kind === "notFound" ? { city, located: found } : null;
    return found;
  }

  function read(city: string, unit: Unit): Outcome {
    const found = placed(city);
    if (found.kind === "notFound") {
      return { kind: "notFound", city };
    }
    if (found.kind !== "found") {
      return found;
    }
    const answer = forecast(found.place, unit);
    return answer.kind === "read"
      ? { kind: "read", title: found.place.title, reading: answer.reading }
      : answer;
  }

  function looked(city: string, unit: Unit): Outcome {
    const now = clock.now();
    const seconds = "answered" in now ? now.answered.seconds : null;
    const key = `${unit.name} ${city}`;
    if (
      remembered?.key === key &&
      isWithin(remembered.seconds, seconds, spanOf(remembered.outcome))
    ) {
      return remembered.outcome;
    }
    const outcome = read(city, unit);
    remembered =
      seconds === null || outcome.kind === "notGranted" ? null : { key, seconds, outcome };
    return outcome;
  }

  function indicated(): Indicator {
    const choice = chosen();
    if (choice.city.kind !== "named") {
      return said(unnamed(choice.city.kind));
    }
    const outcome = looked(choice.city.name, choice.unit);
    if (outcome.kind !== "read") {
      return said(unable(outcome));
    }
    const { temperature, condition } = outcome.reading;
    const value = present([
      temperature === null ? null : degrees(temperature, DEGREES),
      condition?.word ?? null,
    ]).join(" ");
    return said(value.length === 0 ? NO_READING : value);
  }

  function shown(): Panel {
    const choice = chosen();
    const notes = choice.notes.map((label) => ({ label }));
    if (choice.city.kind !== "named") {
      return {
        title: NAME,
        subtitle: hint(choice.city.kind),
        blocks: [{ block: "chips", chips: [{ label: unnamed(choice.city.kind) }, ...notes] }],
      };
    }
    const outcome = looked(choice.city.name, choice.unit);
    if (outcome.kind !== "read") {
      return {
        title: NAME,
        subtitle: reason(outcome),
        blocks: [{ block: "chips", chips: [{ label: unable(outcome) }, ...notes] }],
      };
    }
    return {
      title: NAME,
      subtitle: outcome.title,
      blocks: [
        ...described(outcome.reading, choice.unit),
        { block: "links", links: [{ label: ATTRIBUTION, url: `https://${ATTRIBUTION_HOST}/` }] },
        { block: "chips", chips: [{ label: PLACES }, ...notes] },
      ],
    };
  }

  return {
    describe: () => ({
      contractVersion: CONTRACT_VERSION,
      displayName: NAME,
      contributions: { indicator: true, panel: true },
      permissions: { network: { hosts: [FORECAST_HOST, GEOCODING_HOST, ATTRIBUTION_HOST] } },
      settings: SETTINGS,
    }),
    indicator: indicated,
    panel: shown,
  };
}

function described(reading: Reading, unit: Unit): Block[] {
  const [today, ...next] = reading.days;
  const now = present([
    reading.temperature === null && reading.condition === null
      ? null
      : withValue(
          { title: "Now", subtitle: reading.condition?.description ?? UNKNOWN },
          reading.temperature === null ? null : degrees(reading.temperature, unit.symbol),
        ),
    reading.feelsLike === null
      ? null
      : { title: "Feels like", value: degrees(reading.feelsLike, unit.symbol) },
    reading.wind === null
      ? null
      : { title: "Wind", value: `${Math.round(reading.wind)} ${unit.windSymbol}` },
    today === undefined ? null : daily("Today", today, unit, null),
  ]);
  const blocks: Block[] = now.length === 0 ? [] : [{ block: "rows", rows: now }];
  const chance = today?.precipitation ?? null;
  if (chance !== null) {
    blocks.push({
      block: "meters",
      meters: [
        {
          label: "Chance of precipitation today",
          value: `${Math.round(chance)}%`,
          progress: { completed: Math.round(chance), total: 100 },
        },
      ],
    });
  }
  const sun = present([
    today?.sunrise ? { label: `Sunrise ${today.sunrise}` } : null,
    today?.sunset ? { label: `Sunset ${today.sunset}` } : null,
  ]);
  if (sun.length > 0) {
    blocks.push({ block: "chips", chips: sun });
  }
  const later = present(
    next.map((day) =>
      day.weekday === null ? null : daily(day.weekday, day, unit, precipitationOf(day)),
    ),
  );
  if (later.length > 0) {
    blocks.push({ block: "rows", rows: later });
  }
  if (blocks.length === 0) {
    blocks.push({ block: "chips", chips: [{ label: NO_READING }] });
  }
  return blocks;
}

function daily(title: string, day: Day, unit: Unit, precipitation: string | null): Row | null {
  const range = present([
    day.highest === null ? null : `High ${degrees(day.highest, unit.symbol)}`,
    day.lowest === null ? null : `low ${degrees(day.lowest, unit.symbol)}`,
  ]).join(", ");
  if (range.length === 0 && day.condition === null && precipitation === null) {
    return null;
  }
  const subtitle = present([day.condition?.description ?? UNKNOWN, precipitation]).join(", ");
  return withValue({ title, subtitle }, range.length === 0 ? null : capitalized(range));
}

function precipitationOf(day: Day): string | null {
  return day.precipitation === null
    ? null
    : `${Math.round(day.precipitation)}% chance of precipitation`;
}

function withValue(row: Row, value: string | null): Row {
  return value === null ? row : { ...row, value };
}

function present<Item>(items: (Item | null)[]): Item[] {
  return items.filter((item): item is Item => item !== null);
}

function capitalized(value: string): string {
  return `${value.charAt(0).toUpperCase()}${value.slice(1)}`;
}

function degrees(value: number, symbol: string): string {
  return `${Math.round(value)}${symbol}`;
}

function isWithin(since: number, seconds: number | null, span: number): boolean {
  return seconds !== null && seconds >= since && seconds - since < span;
}

function spanOf(outcome: Outcome): number {
  switch (outcome.kind) {
    case "read":
    case "notFound":
      return FRESH_SECONDS;
    case "limited":
      return LIMITED_SECONDS;
    default:
      return FAILED_SECONDS;
  }
}

function said(value: string): Indicator {
  return { label: NAME, value };
}

function unnamed(kind: Unnamed): string {
  switch (kind) {
    case "missing":
      return "Choose a city";
    case "malformed":
      return "Not a city name";
    case "long":
      return "City name too long";
  }
}

function hint(kind: Unnamed): string {
  switch (kind) {
    case "missing":
      return "Type a city in its settings";
    case "malformed":
      return "Type the name of a city in its settings, in letters";
    case "long":
      return `Type a city of ${MAXIMUM_CITY_LENGTH} characters at most in its settings`;
  }
}

function unable(outcome: Exclude<Outcome, { kind: "read" }>): string {
  switch (outcome.kind) {
    case "notFound":
      return "City not found";
    case "notGranted":
      return "Needs the network";
    case "limited":
      return "Rate limited";
    case "unreachable":
      return "Unreachable";
    case "unreadable":
      return "Unreadable";
  }
}

function reason(outcome: Exclude<Outcome, { kind: "read" }>): string {
  switch (outcome.kind) {
    case "notFound":
      return `Open-Meteo knows no place called ${plain(outcome.city, MAXIMUM_CITY_LENGTH) ?? "that"}`;
    case "notGranted":
      return "Turn on its network in Settings to read the weather";
    case "limited":
      return "Open-Meteo asked to wait, it reads again in a few minutes";
    case "unreachable":
      return "Open-Meteo could not be reached";
    case "unreadable":
      return "The answer of Open-Meteo could not be read";
  }
}
