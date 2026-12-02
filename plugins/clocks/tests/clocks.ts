import { readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, test } from "bun:test";

import type { Panel, Row } from "@blossom/javascript";

import { type Answer, Host, type Scope } from "./host";

const SEARCH = "https://geocoding-api.open-meteo.com/v1/search?name=";
const TOKYO = `${SEARCH}Tokyo&count=1&language=en&format=json`;
const LONDON = `${SEARCH}London&count=1&language=en&format=json`;
const YORK = `${SEARCH}New%20York&count=1&language=en&format=json`;
const FORECAST = "https://api.open-meteo.com/v1/forecast";
const TWO = `${FORECAST}?latitude=35.6895,51.5085&longitude=139.6917,-0.1257&timezone=auto&forecast_days=1`;
const THREE = `${FORECAST}?latitude=35.6895,51.5085,40.7143&longitude=139.6917,-0.1257,-74.0060&timezone=auto&forecast_days=1`;
const ONE = `${FORECAST}?latitude=35.6895&longitude=139.6917&timezone=auto&forecast_days=1`;
const SECONDS = Date.UTC(2026, 11, 2, 18, 14) / 1000;
const HERE = -3 * 60 * 60;
const AT: Scope = { seconds: SECONDS, offsetSeconds: HERE };
const TWO_CITIES: Scope = { ...AT, settings: { cities: "Tokyo, London" } };
const ONLY_TOKYO: Scope = { ...AT, settings: { cities: "Tokyo" } };
const HOUR = 60 * 60;
const PLAIN = /^[\x20-\x7e]+$/;
const LARGE_BODY_SIZE = 2 * 1024 * 1024;

function fixture(name: string): string {
  return readFileSync(join(import.meta.dir, "..", "fixtures", `${name}.json`), "utf8");
}

const ZONES = JSON.parse(fixture("zones")) as unknown[];

function zones(count: number): string {
  return JSON.stringify(ZONES.slice(0, count));
}

function found(status = 200): [string, Answer][] {
  return [
    [TOKYO, { status, body: fixture("tokyo") }],
    [LONDON, { status, body: fixture("london") }],
    [YORK, { status, body: fixture("york") }],
    [TWO, { status: 200, body: zones(2) }],
    [THREE, { status: 200, body: zones(3) }],
  ];
}

function host(answers: [string, Answer][] = found()): Host {
  return new Host(new Map(answers));
}

function rows(panel: Panel): Row[] {
  const block = (panel.blocks ?? []).find((each) => each.block === "rows");
  if (block?.block !== "rows") {
    throw new Error(`the panel has no rows: ${JSON.stringify(panel)}`);
  }
  return block.rows;
}

function chips(panel: Panel): string[] {
  return (panel.blocks ?? []).flatMap((block) =>
    block.block === "chips" ? block.chips.map((chip) => chip.label) : [],
  );
}

function links(panel: Panel): string[] {
  return (panel.blocks ?? []).flatMap((block) =>
    block.block === "links" ? block.links.map((link) => link.url) : [],
  );
}

function texts(value: unknown): string[] {
  if (typeof value === "string") {
    return [value];
  }
  if (typeof value === "object" && value !== null) {
    return Object.values(value).flatMap(texts);
  }
  return [];
}

function expectPlain(panel: Panel): void {
  for (const text of texts(panel)) {
    expect(text).toMatch(PLAIN);
    expect(text.length).toBeLessThanOrEqual(128);
  }
}

test("it asks for the three hosts of Open-Meteo and one setting, and nothing else", () => {
  expect(host().describe()).toEqual({
    contractVersion: 1,
    displayName: "Clocks",
    contributions: { indicator: true, panel: true },
    permissions: {
      network: { hosts: ["geocoding-api.open-meteo.com", "api.open-meteo.com", "open-meteo.com"] },
    },
    settings: [
      {
        key: "cities",
        title: "Cities",
        help: "Up to 6 city names, separated by commas",
        default: "Tokyo, London, New York",
      },
    ],
  });
});

test("without the network it reaches nothing, shows no time and says what it needs", () => {
  const clocks = host();

  expect(clocks.indicator({ ...AT, isGranted: false })).toEqual({
    label: "Clocks",
    value: "Needs the network",
  });
  const panel = clocks.panel({ ...AT, isGranted: false });
  expect(panel.subtitle).toBe("Here 15:14, UTC-3");
  expect(rows(panel)[0]).toEqual({
    title: "Tokyo",
    subtitle: "Not looked up yet",
    value: "Needs the network",
    status: "failed",
  });
  expect(chips(panel)).toEqual(["Turn on its network in Settings to look up the cities"]);
  expect(links(panel)).toEqual([]);
  expect(clocks.asked).toEqual([]);
});

test("the indicator shows the first city and its time, looked up two cities a look", () => {
  const clocks = host();

  expect(clocks.indicator(AT)).toEqual({ label: "Clocks", value: "Tokyo 03:14" });
  expect(clocks.asked).toEqual([TOKYO, LONDON, TWO]);
});

test("the panel has a row per city with its time, its day and its difference with the Mac", () => {
  const clocks = host();
  clocks.indicator(AT);
  const panel = clocks.panel({ ...AT, seconds: SECONDS + 60 });

  expect(panel.title).toBe("Clocks");
  expect(panel.subtitle).toBe("Here 15:15, UTC-3");
  expect(rows(panel)).toEqual([
    { title: "Tokyo", subtitle: "Japan, Asia/Tokyo, 12 hours ahead", value: "03:15 +1 day" },
    {
      title: "London",
      subtitle: "United Kingdom, Europe/London, 3 hours ahead",
      value: "18:15",
    },
    {
      title: "New York",
      subtitle: "United States, America/New_York, 2 hours behind",
      value: "13:15",
    },
  ]);
  expect(chips(panel)).toEqual([]);
  expect(links(panel)).toEqual(["https://open-meteo.com/", "https://open-meteo.com/en/licence"]);
  expect(clocks.asked).toEqual([TOKYO, LONDON, TWO, YORK, THREE]);
  expectPlain(panel);
});

test("a city past the two looked up in a look waits for the next one and says so", () => {
  const panel = host().panel(AT);

  expect(rows(panel)[2]).toEqual({
    title: "New York",
    subtitle: "Not looked up yet",
    value: "Looking up",
    status: "pending",
  });
});

test("it asks the offsets again only after three hours, so a change of summer time shows", () => {
  const clocks = host();
  clocks.panel(TWO_CITIES);
  clocks.panel({ ...TWO_CITIES, seconds: SECONDS + 3 * HOUR - 1 });
  expect(clocks.asked).toEqual([TOKYO, LONDON, TWO]);

  const summer = ZONES.slice(0, 2).map((zone, index) =>
    index === 1 ? { ...(zone as object), utc_offset_seconds: HOUR } : zone,
  );
  clocks.answers.set(TWO, { status: 200, body: JSON.stringify(summer) });
  const panel = clocks.panel({ ...TWO_CITIES, seconds: SECONDS + 3 * HOUR });

  expect(rows(panel)[1]).toEqual({
    title: "London",
    subtitle: "United Kingdom, Europe/London, 4 hours ahead",
    value: "22:14",
  });
  expect(clocks.asked).toEqual([TOKYO, LONDON, TWO, TWO]);
});

test("a clock that goes back asks the offsets again", () => {
  const clocks = host();
  clocks.indicator(TWO_CITIES);
  clocks.indicator({ ...TWO_CITIES, seconds: SECONDS - 1 });

  expect(clocks.asked).toEqual([TOKYO, LONDON, TWO, TWO]);
});

test("a failed refresh keeps the offsets for six hours, then shows no time", () => {
  const clocks = host();
  clocks.indicator(TWO_CITIES);
  clocks.answers.set(TWO, { status: 503, body: "<html>down</html>" });

  const kept = clocks.panel({ ...TWO_CITIES, seconds: SECONDS + 5 * HOUR });
  expect(rows(kept)[0]?.value).toBe("08:14 +1 day");
  expect(chips(kept)).toEqual(["Open-Meteo could not be reached"]);

  const later = { ...TWO_CITIES, seconds: SECONDS + 6 * HOUR };
  expect(clocks.indicator(later)).toEqual({ label: "Clocks", value: "Unreachable" });
  expect(rows(clocks.panel(later))[0]).toEqual({
    title: "Tokyo",
    subtitle: "Japan",
    value: "Unreachable",
    status: "failed",
  });
});

test("a city that keeps failing goes last and never holds back the others", () => {
  const lima = `${SEARCH}Lima&count=1&language=en&format=json`;
  const clocks = host([...found(), [lima, { status: 503, body: "" }]]);
  const scope = { ...AT, settings: { cities: "Lima, Tokyo, London" } };

  expect(clocks.indicator(scope)).toEqual({ label: "Clocks", value: "Unreachable" });
  const panel = clocks.panel({ ...scope, seconds: SECONDS + 60 });

  expect(rows(panel)).toEqual([
    { title: "Lima", subtitle: "Not looked up yet", value: "Unreachable", status: "failed" },
    { title: "Tokyo", subtitle: "Japan, Asia/Tokyo, 12 hours ahead", value: "03:15 +1 day" },
    {
      title: "London",
      subtitle: "United Kingdom, Europe/London, 3 hours ahead",
      value: "18:15",
    },
  ]);
  expect(chips(panel)).toEqual(["Open-Meteo could not be reached"]);
  expect(clocks.asked).toEqual([lima, TOKYO, ONE, LONDON, lima, TWO]);
});

test("a city Open-Meteo does not know is named, ignored and not asked again", () => {
  const nowhere = `${SEARCH}Qwxzv&count=1&language=en&format=json`;
  const clocks = host([
    [nowhere, { status: 200, body: fixture("nowhere") }],
    [TOKYO, { status: 200, body: fixture("tokyo") }],
    [ONE, { status: 200, body: JSON.stringify(ZONES[0]) }],
  ]);
  const scope = { ...AT, settings: { cities: "Qwxzv, Tokyo" } };

  expect(clocks.indicator(scope)).toEqual({ label: "Clocks", value: "Tokyo 03:14" });
  const panel = clocks.panel(scope);
  expect(rows(panel).map((row) => row.title)).toEqual(["Tokyo"]);
  expect(chips(panel)).toEqual(["Not found, ignored: Qwxzv"]);
  expect(clocks.asked).toEqual([nowhere, TOKYO, ONE]);
});

test("only unknown cities say that none was found", () => {
  const nowhere = `${SEARCH}Qwxzv&count=1&language=en&format=json`;
  const clocks = host([[nowhere, { status: 200, body: '{"results":[]}' }]]);
  const scope = { ...AT, settings: { cities: "Qwxzv" } };

  expect(clocks.indicator(scope)).toEqual({ label: "Clocks", value: "No city found" });
  const panel = clocks.panel(scope);
  expect(chips(panel)).toEqual(["Not found, ignored: Qwxzv"]);
  expect(panel.blocks).toHaveLength(1);
});

test("a list typed loosely keeps city names once, in order, and says what it left", () => {
  const typed = [
    " tokyo ",
    "",
    "TOKYO",
    "x",
    "https://evil.example/",
    "Par\u0007is",
    "a".repeat(300),
    "Zürich",
    "Sao  Paulo",
    "St. John's",
    "Rio-de-Janeiro",
    "Kathmandu",
    "Lima",
  ].join(",");
  const clocks = host();
  const panel = clocks.panel({ ...AT, settings: { cities: typed } });

  expect(rows(panel).map((row) => row.title)).toEqual([
    "tokyo",
    "Zurich",
    "Sao Paulo",
    "St. John's",
    "Rio-de-Janeiro",
    "Kathmandu",
  ]);
  expect(chips(panel)).toEqual([
    "Open-Meteo could not be reached",
    "Not a city name, ignored: x and 3 more",
    "Only the first 6 cities are shown",
  ]);
  expect(clocks.asked).toEqual([
    `${SEARCH}tokyo&count=1&language=en&format=json`,
    `${SEARCH}Z%C3%BCrich&count=1&language=en&format=json`,
  ]);
  expectPlain(panel);
});

test("a name outside ASCII is sent encoded", () => {
  const zurich = `${SEARCH}Z%C3%BCrich&count=1&language=en&format=json`;
  const moscow = `${SEARCH}%D0%9C%D0%BE%D1%81%D0%BA%D0%B2%D0%B0&count=1&language=en&format=json`;
  const clocks = host([
    [zurich, { status: 200, body: fixture("nowhere") }],
    [moscow, { status: 200, body: fixture("nowhere") }],
  ]);
  const panel = clocks.panel({ ...AT, settings: { cities: "Zürich, Москва" } });

  expect(clocks.asked).toEqual([zurich, moscow]);
  expect(chips(panel)).toEqual(["Not found, ignored: Zurich and 1 more"]);
});

test("a list with nothing to read asks nothing and says so", () => {
  const clocks = host();
  const scope = { ...AT, settings: { cities: " , ,%%%" } };

  expect(clocks.indicator(scope)).toEqual({ label: "Clocks", value: "No cities chosen" });
  const panel = clocks.panel(scope);
  expect(panel.subtitle).toBe("Choose cities in its settings");
  expect(chips(panel)).toEqual(["No cities chosen", "Not a city name, ignored: %%%"]);
  expect(clocks.asked).toEqual([]);
});

test("without the clock of the Mac it asks nothing and shows no time", () => {
  const clocks = host();

  expect(clocks.indicator({ isClockBroken: true })).toEqual({
    label: "Clocks",
    value: "Clock unavailable",
  });
  expect(chips(clocks.panel({ isClockBroken: true }))).toEqual(["Clock unavailable"]);
  expect(clocks.asked).toEqual([]);
});

test("names that reorder, hide or run long are made plain and cut", () => {
  const body = JSON.stringify({
    results: [
      {
        name: `‮To\u0000kyo 😀 São ${"L".repeat(500)}`,
        country: "⁦Ja​pan⁩",
        latitude: 35.6895,
        longitude: 139.69171,
      },
    ],
  });
  const zone = { utc_offset_seconds: 32400, timezone: "‮Asia/Tokyo" };
  const clocks = host([
    [TOKYO, { status: 200, body }],
    [ONE, { status: 200, body: JSON.stringify([zone]) }],
  ]);
  const scope = { ...AT, settings: { cities: "Tokyo" } };
  const panel = clocks.panel(scope);

  expect(rows(panel)[0]).toEqual({
    title: `To kyo Sao ${"L".repeat(53)}`,
    subtitle: "Ja pan, 12 hours ahead",
    value: "03:14 +1 day",
  });
  expect(clocks.indicator(scope)).toEqual({ label: "Clocks", value: "03:14" });
  expectPlain(panel);
});

test("a place of the wrong shape falls back to the name typed or fails plainly", () => {
  const cases: [string, string][] = [
    ['{"results":[{"name":7,"latitude":35.6895,"longitude":139.69171}]}', "03:14 +1 day"],
    ['{"results":[{"latitude":200,"longitude":139.69171}]}', "Unreadable"],
    ['{"results":[{"latitude":"35","longitude":139.69171}]}', "Unreadable"],
    ['{"results":[null]}', "Unreadable"],
    ['{"results":"Tokyo"}', "Unreadable"],
    ["[]", "Unreadable"],
    ["null", "Unreadable"],
    ['{"results":[', "Unreadable"],
    ["", "Unreadable"],
  ];
  for (const [body, value] of cases) {
    const clocks = host([
      [TOKYO, { status: 200, body }],
      [ONE, { status: 200, body: JSON.stringify(ZONES[0]) }],
    ]);
    const scope = { ...AT, settings: { cities: "Tokyo" } };
    const panel = clocks.panel(scope);
    expect(rows(panel)[0]).toMatchObject({ title: "Tokyo", value });
    expectPlain(panel);
  }
});

test("offsets broken, absurd or of the wrong count show no time", () => {
  const cases: unknown[] = [
    [{ utc_offset_seconds: 32400.5 }],
    [{ utc_offset_seconds: 99999 }],
    [{ utc_offset_seconds: "32400" }],
    [{ utc_offset_seconds: 30 }],
    [{ timezone: "Asia/Tokyo" }],
    [ZONES[0], ZONES[1]],
    [],
    { error: true, reason: "Latitude must be in range of -90 to 90" },
  ];
  for (const zone of cases) {
    const clocks = host([
      [TOKYO, { status: 200, body: fixture("tokyo") }],
      [ONE, { status: 200, body: JSON.stringify(zone) }],
    ]);
    const scope = { ...AT, settings: { cities: "Tokyo" } };
    expect(clocks.indicator(scope)).toEqual({ label: "Clocks", value: "Unreadable" });
    expect(chips(clocks.panel(scope))).toEqual(["The answer of Open-Meteo could not be read"]);
  }
});

test("an answer huge, limited, refused or redirected leaves it answering", () => {
  const cases: [number, string, string][] = [
    [200, `{"results":[${'"x",'.repeat(LARGE_BODY_SIZE / 4)}"x"]}`, "Unreadable"],
    [400, '{"error":true,"reason":"Parameter count must be between 1 and 100."}', "Unreachable"],
    [429, '{"error":true,"reason":"Minutely API request limit exceeded"}', "Rate limited"],
    [503, "<html>down</html>", "Unreachable"],
    [301, "", "Unreachable"],
  ];
  for (const [status, body, value] of cases) {
    const clocks = host([[TOKYO, { status, body }]]);
    expect(clocks.indicator(ONLY_TOKYO)).toEqual({ label: "Clocks", value });
    expect(clocks.asked).toEqual([TOKYO]);
  }
  expect(host([]).indicator(AT)).toEqual({ label: "Clocks", value: "Unreachable" });
});

test("after a rate limit it asks nothing for five minutes", () => {
  const clocks = host([[TOKYO, { status: 429, body: "" }]]);

  expect(clocks.indicator(ONLY_TOKYO)).toEqual({ label: "Clocks", value: "Rate limited" });
  expect(chips(clocks.panel({ ...ONLY_TOKYO, seconds: SECONDS + 100 }))[0]).toBe(
    "Open-Meteo asked to wait, it asks again in a few minutes",
  );
  clocks.indicator({ ...ONLY_TOKYO, seconds: SECONDS + 299 });
  clocks.indicator({ ...ONLY_TOKYO, seconds: SECONDS + 300 });
  clocks.indicator({ ...ONLY_TOKYO, seconds: SECONDS + 301 });

  expect(clocks.asked).toEqual([TOKYO, TOKYO]);
});

test("a Mac on UTC says it is the same time in London", () => {
  const clocks = host();
  const panel = clocks.panel({ ...TWO_CITIES, offsetSeconds: 0 });

  expect(panel.subtitle).toBe("Here 18:14, UTC");
  expect(rows(panel)[1]?.subtitle).toBe("United Kingdom, Europe/London, same time as here");
});
