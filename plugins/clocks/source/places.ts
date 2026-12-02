import { type Failure, asked, field } from "./answer";
import { plain } from "./plain";

export const GEOCODING_HOST = "geocoding-api.open-meteo.com";

const NAME_LENGTH = 64;
const COUNTRY_LENGTH = 40;
const HIGHEST_LATITUDE = 90;
const HIGHEST_LONGITUDE = 180;

export interface Place {
  name: string;
  country: string | null;
  latitude: number;
  longitude: number;
}

type Located =
  | { kind: "found"; place: Place }
  | { kind: "missing" }
  | { kind: "failed"; failure: Failure };

function address(city: string): string {
  return `https://${GEOCODING_HOST}/v1/search?name=${encodeURIComponent(city)}&count=1&language=en&format=json`;
}

export function located(city: string): Located {
  const answer = asked(address(city));
  if (answer.kind === "failed") {
    return answer;
  }
  if (typeof answer.value !== "object" || answer.value === null || Array.isArray(answer.value)) {
    return { kind: "failed", failure: "unreadable" };
  }
  const results = field(answer.value, "results");
  if (results === undefined) {
    return { kind: "missing" };
  }
  if (!Array.isArray(results)) {
    return { kind: "failed", failure: "unreadable" };
  }
  if (results.length === 0) {
    return { kind: "missing" };
  }
  const place = placed(results[0], city);
  return place === null ? { kind: "failed", failure: "unreadable" } : { kind: "found", place };
}

function placed(result: unknown, city: string): Place | null {
  const latitude = field(result, "latitude");
  const longitude = field(result, "longitude");
  if (!isWithin(latitude, HIGHEST_LATITUDE) || !isWithin(longitude, HIGHEST_LONGITUDE)) {
    return null;
  }
  const name = field(result, "name");
  const country = field(result, "country");
  return {
    name:
      (typeof name === "string" ? plain(name, NAME_LENGTH) : null) ??
      plain(city, NAME_LENGTH) ??
      "A city",
    country: typeof country === "string" ? plain(country, COUNTRY_LENGTH) : null,
    latitude,
    longitude,
  };
}

function isWithin(value: unknown, bound: number): value is number {
  return typeof value === "number" && value >= -bound && value <= bound;
}
