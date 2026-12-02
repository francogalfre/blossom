import { type Setting, settings } from "@blossom/javascript";

import { plain } from "./plain";

const MAXIMUM_CITIES = 6;
const DEFAULT_CITIES = "Tokyo, London, New York";

const CITIES_KEY = "cities";
const SEPARATOR = ",";
const SPACES = /\s+/gu;
const CITY_NAME = /^[\p{L}\p{M}\p{N} .'()-]+$/u;
const SHORTEST_NAME = 2;
const LONGEST_NAME = 64;
const SHOWN_ENTRY_LENGTH = 32;

export const SETTINGS: Setting[] = [
  {
    key: CITIES_KEY,
    title: "Cities",
    help: `Up to ${MAXIMUM_CITIES} city names, separated by commas`,
    default: DEFAULT_CITIES,
  },
];

interface Choice {
  cities: string[];
  notes: string[];
}

export function chosen(): Choice {
  const reply = settings.values();
  const values = "answered" in reply ? reply.answered : {};
  const notes: string[] = [];
  const entries = (values[CITIES_KEY] ?? DEFAULT_CITIES)
    .split(SEPARATOR)
    .map((entry) => entry.replace(SPACES, " ").trim())
    .filter((entry) => entry.length > 0);
  const named = entries.filter(isCityName);
  const ignored = entries.filter((entry) => !isCityName(entry));
  const cities = named.filter(
    (city, index) => named.findIndex((other) => keyOf(other) === keyOf(city)) === index,
  );
  if (ignored.length > 0) {
    notes.push(`Not a city name, ignored: ${listed(ignored)}`);
  }
  if (cities.length > MAXIMUM_CITIES) {
    notes.push(`Only the first ${MAXIMUM_CITIES} cities are shown`);
  }
  return { cities: cities.slice(0, MAXIMUM_CITIES), notes };
}

export function keyOf(city: string): string {
  return city.toLowerCase();
}

export function listed(entries: string[]): string {
  const [first = ""] = entries;
  const shown = plain(first, SHOWN_ENTRY_LENGTH) ?? "an entry";
  return entries.length > 1 ? `${shown} and ${entries.length - 1} more` : shown;
}

function isCityName(entry: string): boolean {
  return entry.length >= SHORTEST_NAME && entry.length <= LONGEST_NAME && CITY_NAME.test(entry);
}
