import { type Failure, asked, field } from "./answer";
import type { Place } from "./places";

export const FORECAST_HOST = "api.open-meteo.com";

const COORDINATE_DECIMALS = 4;
const LARGEST_OFFSET_SECONDS = 14 * 60 * 60;
const SECONDS_IN_MINUTE = 60;
const ZONE_NAME = /^[A-Za-z0-9_+-]+(\/[A-Za-z0-9_+-]+){0,2}$/;
const ZONE_NAME_LENGTH = 40;

export interface Zone {
  name: string | null;
  offsetSeconds: number;
}

type Zoned = { kind: "zoned"; zones: Zone[] } | { kind: "failed"; failure: Failure };

function address(places: Place[]): string {
  const latitudes = places.map((place) => place.latitude.toFixed(COORDINATE_DECIMALS));
  const longitudes = places.map((place) => place.longitude.toFixed(COORDINATE_DECIMALS));
  return `https://${FORECAST_HOST}/v1/forecast?latitude=${latitudes.join(",")}&longitude=${longitudes.join(",")}&timezone=auto&forecast_days=1`;
}

export function zoned(places: Place[]): Zoned {
  const answer = asked(address(places));
  if (answer.kind === "failed") {
    return answer;
  }
  const items = Array.isArray(answer.value) ? (answer.value as unknown[]) : [answer.value];
  if (items.length !== places.length) {
    return { kind: "failed", failure: "unreadable" };
  }
  const zones = items.map(zoneOf);
  return zones.every((zone) => zone !== null)
    ? { kind: "zoned", zones }
    : { kind: "failed", failure: "unreadable" };
}

function zoneOf(item: unknown): Zone | null {
  const offsetSeconds = field(item, "utc_offset_seconds");
  if (
    typeof offsetSeconds !== "number" ||
    !Number.isInteger(offsetSeconds) ||
    Math.abs(offsetSeconds) > LARGEST_OFFSET_SECONDS ||
    offsetSeconds % SECONDS_IN_MINUTE !== 0
  ) {
    return null;
  }
  const name = field(item, "timezone");
  const isZoneName =
    typeof name === "string" && name.length <= ZONE_NAME_LENGTH && ZONE_NAME.test(name);
  return { name: isZoneName ? name : null, offsetSeconds };
}
