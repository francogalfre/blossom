import { type Failure, fetched, field, within } from "./answer";
import { plain } from "./plain";

export const GEOCODING_HOST = "geocoding-api.open-meteo.com";

const NAME_LENGTH = 60;
const COORDINATE_DECIMALS = 2;

export interface Place {
  title: string;
  latitude: number;
  longitude: number;
}

export type Located = { kind: "found"; place: Place } | { kind: "notFound" } | Failure;

function geocoding(city: string): string {
  const name = encodeURIComponent(city);
  return `https://${GEOCODING_HOST}/v1/search?name=${name}&count=1&language=en&format=json`;
}

export function located(city: string): Located {
  const answer = fetched(geocoding(city));
  if (answer.kind !== "answered") {
    return answer;
  }
  if (
    typeof answer.document !== "object" ||
    answer.document === null ||
    Array.isArray(answer.document)
  ) {
    return { kind: "unreadable" };
  }
  const results = field(answer.document, "results");
  if (results === undefined || (Array.isArray(results) && results.length === 0)) {
    return { kind: "notFound" };
  }
  const [first] = Array.isArray(results) ? (results as unknown[]) : [];
  const latitude = within(field(first, "latitude"), -90, 90);
  const longitude = within(field(first, "longitude"), -180, 180);
  if (latitude === null || longitude === null) {
    return { kind: "unreadable" };
  }
  return {
    kind: "found",
    place: { title: titled(first, latitude, longitude), latitude, longitude },
  };
}

function titled(result: unknown, latitude: number, longitude: number): string {
  const name = text(field(result, "name"));
  const country = text(field(result, "country"));
  if (name === null) {
    return `${latitude.toFixed(COORDINATE_DECIMALS)}, ${longitude.toFixed(COORDINATE_DECIMALS)}`;
  }
  return country === null || country === name ? name : `${name}, ${country}`;
}

function text(value: unknown): string | null {
  return typeof value === "string" ? plain(value, NAME_LENGTH) : null;
}
