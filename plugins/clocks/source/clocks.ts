import {
  type Block,
  CONTRACT_VERSION,
  type Chip,
  IndicatorLimits,
  type Indicator,
  type Link,
  type Moment,
  type Panel,
  type Plugin,
  type Row,
  StageStatus,
  clock,
} from "@blossom/javascript";

import type { Failure } from "./answer";
import { SETTINGS, chosen, keyOf, listed } from "./choice";
import { plain } from "./plain";
import { GEOCODING_HOST, type Place, located } from "./places";
import { clockAt, dayShift, daysApart, difference, universal } from "./time";
import { FORECAST_HOST, type Zone, zoned } from "./zones";

const NAME = "Clocks";
const SITE_HOST = "open-meteo.com";
const LOOKUPS_PER_LOOK = 2;
const REFRESH_SECONDS = 3 * 60 * 60;
const KEPT_SECONDS = 6 * 60 * 60;
const LIMITED_SECONDS = 5 * 60;
const CITY_LENGTH = 64;
const NO_CITIES = "No cities chosen";
const NO_CLOCK = "Clock unavailable";
const LOOKING_UP = "Looking up";
const LINKS: Link[] = [
  { label: "Time zones by Open-Meteo.com", url: `https://${SITE_HOST}/` },
  {
    label: "Open-Meteo data under CC BY 4.0, locations from GeoNames",
    url: `https://${SITE_HOST}/en/licence`,
  },
];

type Found = { kind: "found"; place: Place } | { kind: "missing" };

interface Checked {
  zone: Zone;
  seconds: number;
}

type Clock =
  | { kind: "missing"; city: string }
  | { kind: "pending"; city: string }
  | { kind: "unzoned"; place: Place }
  | { kind: "zoned"; place: Place; zone: Zone };

export function clocks(): Plugin {
  const places = new Map<string, Found>();
  const zones = new Map<string, Checked>();
  const stumbled = new Set<string>();
  let limitedSince: number | null = null;

  function looked(cities: string[], seconds: number): Failure | null {
    if (limitedSince !== null && isWithin(limitedSince, seconds, LIMITED_SECONDS)) {
      return "limited";
    }
    const lookupFailure = lookedUp(cities);
    const failure =
      lookupFailure !== null && isEveryRequestStopped(lookupFailure)
        ? lookupFailure
        : (rezoned(cities, seconds) ?? lookupFailure);
    limitedSince = failure === "limited" ? seconds : null;
    return failure;
  }

  function lookedUp(cities: string[]): Failure | null {
    const unknown = cities
      .filter((city) => !places.has(keyOf(city)))
      .toSorted(
        (first, second) => Number(stumbled.has(keyOf(first))) - Number(stumbled.has(keyOf(second))),
      )
      .slice(0, LOOKUPS_PER_LOOK);
    let failure: Failure | null = null;
    for (const city of unknown) {
      const result = located(city);
      if (result.kind !== "failed") {
        places.set(keyOf(city), result);
        stumbled.delete(keyOf(city));
        continue;
      }
      failure = result.failure;
      stumbled.add(keyOf(city));
      if (isEveryRequestStopped(failure)) {
        return failure;
      }
    }
    return failure;
  }

  function rezoned(cities: string[], seconds: number): Failure | null {
    const found = cities.flatMap((city) => {
      const place = places.get(keyOf(city));
      return place?.kind === "found" ? [{ key: keyOf(city), place: place.place }] : [];
    });
    const isDue = found.some(({ key }) => {
      const checked = zones.get(key);
      return checked === undefined || !isWithin(checked.seconds, seconds, REFRESH_SECONDS);
    });
    if (!isDue) {
      return null;
    }
    const result = zoned(found.map(({ place }) => place));
    if (result.kind === "failed") {
      return result.failure;
    }
    result.zones.forEach((zone, index) => {
      const key = found[index]?.key;
      if (key !== undefined) {
        zones.set(key, { zone, seconds });
      }
    });
    return null;
  }

  function clocksOf(cities: string[], seconds: number): Clock[] {
    return cities.map((city) => {
      const found = places.get(keyOf(city));
      if (found === undefined) {
        return { kind: "pending", city };
      }
      if (found.kind === "missing") {
        return { kind: "missing", city };
      }
      const checked = zones.get(keyOf(city));
      return checked !== undefined && isWithin(checked.seconds, seconds, KEPT_SECONDS)
        ? { kind: "zoned", place: found.place, zone: checked.zone }
        : { kind: "unzoned", place: found.place };
    });
  }

  function indicated(): Indicator {
    const choice = chosen();
    if (choice.cities.length === 0) {
      return said(NO_CITIES);
    }
    const now = moment();
    if (now === null) {
      return said(NO_CLOCK);
    }
    const failure = looked(choice.cities, now.seconds);
    const first = clocksOf(choice.cities, now.seconds).find((entry) => entry.kind !== "missing");
    if (first === undefined) {
      return said("No city found");
    }
    if (first.kind !== "zoned") {
      return said(failure === null ? LOOKING_UP : unable(failure));
    }
    const time = clockAt(now.seconds, first.zone.offsetSeconds);
    const named = `${first.place.name} ${time}`;
    return said(named.length <= IndicatorLimits.maximumValueLength ? named : time);
  }

  function paneled(): Panel {
    const choice = chosen();
    const notes = choice.notes.map((label) => ({ label }));
    if (choice.cities.length === 0) {
      return {
        title: NAME,
        subtitle: "Choose cities in its settings",
        blocks: [{ block: "chips", chips: [{ label: NO_CITIES }, ...notes] }],
      };
    }
    const now = moment();
    if (now === null) {
      return {
        title: NAME,
        subtitle: "The clock of the Mac could not be read",
        blocks: [{ block: "chips", chips: [{ label: NO_CLOCK }] }],
      };
    }
    const failure = looked(choice.cities, now.seconds);
    const entries = clocksOf(choice.cities, now.seconds);
    const rows = entries.flatMap((entry) => row(entry, now, failure) ?? []);
    const missing = entries.flatMap((entry) => (entry.kind === "missing" ? [entry.city] : []));
    const chips: Chip[] = [
      ...(failure === null ? [] : [{ label: reason(failure) }]),
      ...(missing.length > 0 ? [{ label: `Not found, ignored: ${listed(missing)}` }] : []),
      ...notes,
    ];
    const blocks: Block[] = [];
    if (rows.length > 0) {
      blocks.push({ block: "rows", rows });
    }
    if (chips.length > 0) {
      blocks.push({ block: "chips", chips });
    }
    if (zones.size > 0) {
      blocks.push({ block: "links", links: LINKS });
    }
    return {
      title: NAME,
      subtitle: `Here ${clockAt(now.seconds, now.offsetSeconds)}, ${universal(now.offsetSeconds)}`,
      blocks,
    };
  }

  return {
    describe: () => ({
      contractVersion: CONTRACT_VERSION,
      displayName: NAME,
      contributions: { indicator: true, panel: true },
      permissions: { network: { hosts: [GEOCODING_HOST, FORECAST_HOST, SITE_HOST] } },
      settings: SETTINGS,
    }),
    indicator: indicated,
    panel: paneled,
  };
}

function row(entry: Clock, now: Moment, failure: Failure | null): Row | null {
  switch (entry.kind) {
    case "missing":
      return null;
    case "pending":
      return {
        title: plain(entry.city, CITY_LENGTH) ?? "A city",
        subtitle: "Not looked up yet",
        ...waiting(failure),
      };
    case "unzoned":
      return {
        title: entry.place.name,
        subtitle: entry.place.country ?? "Its time zone is not read yet",
        ...waiting(failure),
      };
    case "zoned": {
      const offset = entry.zone.offsetSeconds;
      const days = dayShift(daysApart(now.seconds, offset, now.offsetSeconds));
      const time = clockAt(now.seconds, offset);
      return {
        title: entry.place.name,
        subtitle: [entry.place.country, entry.zone.name, difference(offset, now.offsetSeconds)]
          .filter((part) => part !== null)
          .join(", "),
        value: days === null ? time : `${time} ${days}`,
      };
    }
  }
}

function waiting(failure: Failure | null): Pick<Row, "value" | "status"> {
  return failure === null
    ? { value: LOOKING_UP, status: StageStatus.pending }
    : { value: unable(failure), status: StageStatus.failed };
}

function moment(): Moment | null {
  const now = clock.now();
  return "answered" in now ? now.answered : null;
}

function isEveryRequestStopped(failure: Failure): boolean {
  return failure === "notGranted" || failure === "limited";
}

function isWithin(since: number, seconds: number, span: number): boolean {
  return seconds >= since && seconds - since < span;
}

function said(value: string): Indicator {
  return { label: NAME, value };
}

function unable(failure: Failure): string {
  switch (failure) {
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

function reason(failure: Failure): string {
  switch (failure) {
    case "notGranted":
      return "Turn on its network in Settings to look up the cities";
    case "limited":
      return "Open-Meteo asked to wait, it asks again in a few minutes";
    case "unreachable":
      return "Open-Meteo could not be reached";
    case "unreadable":
      return "The answer of Open-Meteo could not be read";
  }
}
