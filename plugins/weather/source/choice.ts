import { type Setting, settings } from "@blossom/javascript";

import { plain } from "./plain";

export const MAXIMUM_CITY_LENGTH = 64;

const CITY_KEY = "city";
const UNIT_KEY = "unit";
const MINIMUM_CITY_LENGTH = 2;
const SHOWN_ENTRY_LENGTH = 32;
const SPACES = /\s+/gu;
const CITY = /^[\p{L}\p{N}][\p{L}\p{M}\p{N} .,'’-]*$/u;

export interface Unit {
  name: string;
  wind: string;
  symbol: string;
  windSymbol: string;
  lowestTemperature: number;
  highestTemperature: number;
  fastestWind: number;
}

const CELSIUS: Unit = {
  name: "celsius",
  wind: "kmh",
  symbol: "°C",
  windSymbol: "km/h",
  lowestTemperature: -100,
  highestTemperature: 70,
  fastestWind: 500,
};

const FAHRENHEIT: Unit = {
  name: "fahrenheit",
  wind: "mph",
  symbol: "°F",
  windSymbol: "mph",
  lowestTemperature: -148,
  highestTemperature: 158,
  fastestWind: 311,
};

const UNITS = new Map([CELSIUS, FAHRENHEIT].map((unit) => [unit.name, unit]));

export const SETTINGS: Setting[] = [
  {
    key: CITY_KEY,
    title: "City",
    help: "The name of a city, such as Lisbon or Paris, France",
    default: "",
  },
  {
    key: UNIT_KEY,
    title: "Unit",
    help: "celsius or fahrenheit",
    default: CELSIUS.name,
  },
];

export type City =
  | { kind: "named"; name: string }
  | { kind: "missing" }
  | { kind: "malformed" }
  | { kind: "long" };

interface Choice {
  city: City;
  unit: Unit;
  notes: string[];
}

export function chosen(): Choice {
  const reply = settings.values();
  const values = "answered" in reply ? reply.answered : {};
  const notes: string[] = [];
  const city = cityOf(values[CITY_KEY] ?? "");
  const unit = unitOf(values[UNIT_KEY] ?? CELSIUS.name, notes);
  return { city, unit, notes };
}

function cityOf(value: string): City {
  const name = value.normalize("NFC").replace(SPACES, " ").trim();
  const length = [...name].length;
  if (length === 0) {
    return { kind: "missing" };
  }
  if (length > MAXIMUM_CITY_LENGTH) {
    return { kind: "long" };
  }
  if (length < MINIMUM_CITY_LENGTH || !CITY.test(name)) {
    return { kind: "malformed" };
  }
  return { kind: "named", name };
}

function unitOf(value: string, notes: string[]): Unit {
  const name = value.trim().toLowerCase();
  const unit = UNITS.get(name);
  if (unit !== undefined) {
    return unit;
  }
  const shown = plain(name, SHOWN_ENTRY_LENGTH) ?? "an empty one";
  notes.push(`Unknown unit ${shown}, shown in ${CELSIUS.name}`);
  return CELSIUS;
}
