import { readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, test } from "bun:test";

import type { Panel, Row } from "@blossom/javascript";

import { type Answer, Host } from "./host";

const SEARCH = "https://geocoding-api.open-meteo.com/v1/search";
const FORECAST = "https://api.open-meteo.com/v1/forecast";
const VARIABLES = [
  "current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m",
  "daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset",
  "timezone=auto&forecast_days=4",
].join("&");
const BERLIN = `${SEARCH}?name=Berlin&count=1&language=en&format=json`;
const CELSIUS = `${FORECAST}?latitude=52.5244&longitude=13.4105&${VARIABLES}&temperature_unit=celsius&wind_speed_unit=kmh`;
const FAHRENHEIT = `${FORECAST}?latitude=52.5244&longitude=13.4105&${VARIABLES}&temperature_unit=fahrenheit&wind_speed_unit=mph`;
const PLACE = fixture("place.json");
const READING = fixture("forecast.json");
const CITY = { city: "Berlin" };
const PLAIN = /^[\x20-\x7e°À-ÖØ-öø-ɏ]+$/u;
const LARGE_BODY_SIZE = 2 * 1024 * 1024;

function fixture(name: string): string {
  return readFileSync(join(import.meta.dir, "..", "fixtures", name), "utf8");
}

function host(answers: [string, Answer][] = []): Host {
  return new Host(
    new Map([
      [BERLIN, { status: 200, body: PLACE }],
      [CELSIUS, { status: 200, body: READING }],
      ...answers,
    ]),
  );
}

function forecasting(body: string, status = 200): Host {
  return host([[CELSIUS, { status, body }]]);
}

function locating(body: string, status = 200): Host {
  return host([[BERLIN, { status, body }]]);
}

function reading(change: (document: Record<string, Record<string, unknown>>) => void): string {
  const document = JSON.parse(READING) as Record<string, Record<string, unknown>>;
  change(document);
  return JSON.stringify(document);
}

function chips(panel: Panel): string[] {
  return (panel.blocks ?? []).flatMap((block) =>
    block.block === "chips" ? block.chips.map((chip) => chip.label) : [],
  );
}

function now(panel: Panel): Row | undefined {
  const [block] = panel.blocks ?? [];
  return block?.block === "rows" ? block.rows[0] : undefined;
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

test("it asks for the two hosts of Open-Meteo and its page, and two settings", () => {
  expect(host().describe()).toEqual({
    contractVersion: 1,
    displayName: "Weather",
    contributions: { indicator: true, panel: true },
    permissions: {
      network: { hosts: ["api.open-meteo.com", "geocoding-api.open-meteo.com", "open-meteo.com"] },
    },
    settings: [
      {
        key: "city",
        title: "City",
        help: "The name of a city, such as Lisbon or Paris, France",
        default: "",
      },
      { key: "unit", title: "Unit", help: "celsius or fahrenheit", default: "celsius" },
    ],
  });
});

test("without a city it asks nothing and says to choose one", () => {
  const weather = host();

  expect(weather.indicator()).toEqual({ label: "Weather", value: "Choose a city" });
  const panel = weather.panel();
  expect(panel.subtitle).toBe("Type a city in its settings");
  expect(chips(panel)).toEqual(["Choose a city"]);
  expect(weather.indicator({ settings: { city: "   " } }).value).toBe("Choose a city");
  expect(weather.asked).toEqual([]);
});

test("without the network it reaches nothing and says what it needs", () => {
  const weather = host();

  expect(weather.indicator({ isGranted: false, settings: CITY })).toEqual({
    label: "Weather",
    value: "Needs the network",
  });
  const panel = weather.panel({ isGranted: false, settings: CITY });
  expect(panel.subtitle).toBe("Turn on its network in Settings to read the weather");
  expect(chips(panel)).toEqual(["Needs the network"]);
  expect(weather.asked).toEqual([]);
});

test("the indicator shows the temperature and the state in a word", () => {
  const weather = host();

  expect(weather.indicator({ settings: CITY })).toEqual({ label: "Weather", value: "4° Rain" });
  expect(weather.asked).toEqual([BERLIN, CELSIUS]);
});

test("the panel shows now, today, the next three days and the attribution", () => {
  const panel = host().panel({ settings: CITY });

  expect(panel).toEqual({
    title: "Weather",
    subtitle: "Berlin, Deutschland",
    blocks: [
      {
        block: "rows",
        rows: [
          { title: "Now", subtitle: "Slight rain", value: "4°C" },
          { title: "Feels like", value: "0°C" },
          { title: "Wind", value: "15 km/h" },
          { title: "Today", subtitle: "Slight rain", value: "High 5°C, low 1°C" },
        ],
      },
      {
        block: "meters",
        meters: [
          {
            label: "Chance of precipitation today",
            value: "84%",
            progress: { completed: 84, total: 100 },
          },
        ],
      },
      { block: "chips", chips: [{ label: "Sunrise 07:56" }, { label: "Sunset 15:55" }] },
      {
        block: "rows",
        rows: [
          {
            title: "Thursday",
            subtitle: "Overcast, 23% chance of precipitation",
            value: "High 3°C, low -1°C",
          },
          {
            title: "Friday",
            subtitle: "Slight snowfall, 61% chance of precipitation",
            value: "High 1°C, low -2°C",
          },
          {
            title: "Saturday",
            subtitle: "Clear sky, 3% chance of precipitation",
            value: "High -1°C, low -6°C",
          },
        ],
      },
      {
        block: "links",
        links: [{ label: "Weather data by Open-Meteo.com", url: "https://open-meteo.com/" }],
      },
      { block: "chips", chips: [{ label: "Location data by GeoNames" }] },
    ],
  });
});

test("fahrenheit asks for it and for miles per hour, and keeps the place it found", () => {
  const weather = host([[FAHRENHEIT, { status: 200, body: READING }]]);
  const settings = { city: "Berlin", unit: " Fahrenheit " };

  weather.indicator({ settings: CITY });
  const panel = weather.panel({ settings });

  expect(panel.blocks?.[0]).toMatchObject({
    rows: [
      { title: "Now", value: "4°F" },
      { title: "Feels like", value: "0°F" },
      { title: "Wind", value: "15 mph" },
      { title: "Today", value: "High 5°F, low 1°F" },
    ],
  });
  expect(weather.asked).toEqual([BERLIN, CELSIUS, FAHRENHEIT]);
});

test("an unknown unit is shown in celsius and says so, made plain", () => {
  const weather = host();
  const panel = weather.panel({ settings: { city: "Berlin", unit: " Kelvin‮\u0007 " } });

  expect(chips(panel).slice(-2)).toEqual([
    "Location data by GeoNames",
    "Unknown unit kelvin, shown in celsius",
  ]);
  expect(weather.asked).toEqual([BERLIN, CELSIUS]);
  expectPlain(panel);
});

test("it reads again only after ten minutes, a change of unit or a clock that went back", () => {
  const weather = host([[FAHRENHEIT, { status: 200, body: READING }]]);
  const fahrenheit = { city: "Berlin", unit: "fahrenheit" };

  weather.indicator({ settings: CITY, seconds: 1000 });
  weather.panel({ settings: CITY, seconds: 1599 });
  weather.indicator({ settings: CITY, seconds: 1600 });
  weather.panel({ settings: fahrenheit, seconds: 1601 });
  weather.panel({ settings: fahrenheit, seconds: 1700 });
  weather.panel({ settings: fahrenheit, seconds: 900 });

  expect(weather.asked).toEqual([BERLIN, CELSIUS, CELSIUS, FAHRENHEIT, FAHRENHEIT]);
});

test("a city is looked up once and found again for a new city", () => {
  const lisbon = `${SEARCH}?name=Lisboa&count=1&language=en&format=json`;
  const place = JSON.stringify({
    results: [{ name: "Lisbon", country: "Portugal", latitude: 38.71667, longitude: -9.13333 }],
  });
  const near = `${FORECAST}?latitude=38.7167&longitude=-9.1333&${VARIABLES}&temperature_unit=celsius&wind_speed_unit=kmh`;
  const weather = host([
    [lisbon, { status: 200, body: place }],
    [near, { status: 200, body: READING }],
  ]);

  weather.indicator({ settings: CITY, seconds: 0 });
  weather.indicator({ settings: CITY, seconds: 700 });
  const panel = weather.panel({ settings: { city: "  Lisboa " }, seconds: 701 });

  expect(panel.subtitle).toBe("Lisbon, Portugal");
  expect(weather.asked).toEqual([BERLIN, CELSIUS, CELSIUS, lisbon, near]);
});

test("a city it cannot find says so and is not looked up again for ten minutes", () => {
  const nowhere = `${SEARCH}?name=Nowhereville&count=1&language=en&format=json`;
  const weather = host([[nowhere, { status: 200, body: '{"generationtime_ms":0.08}' }]]);
  const settings = { city: "Nowhereville" };

  expect(weather.indicator({ settings, seconds: 0 })).toEqual({
    label: "Weather",
    value: "City not found",
  });
  const panel = weather.panel({ settings, seconds: 60 });
  expect(panel.subtitle).toBe("Open-Meteo knows no place called Nowhereville");
  expect(chips(panel)).toEqual(["City not found"]);
  weather.indicator({ settings, seconds: 700 });
  expect(weather.asked).toEqual([nowhere]);
  expect(locating('{"results":[]}').indicator({ settings: CITY }).value).toBe("City not found");
});

test("a name of letters of any script, with accents or a country, is asked for encoded", () => {
  const cases: [string, string][] = [
    ["Zürich", "Z%C3%BCrich"],
    ["São Paulo, Brazil", "S%C3%A3o%20Paulo%2C%20Brazil"],
    ["東京", "%E6%9D%B1%E4%BA%AC"],
    ["Saint-Étienne", "Saint-%C3%89tienne"],
    ["L'Aquila", "L'Aquila"],
    ["Zürich", "Z%C3%BCrich"],
    ["New   York", "New%20York"],
  ];
  for (const [city, name] of cases) {
    const weather = host();
    weather.indicator({ settings: { city } });
    expect(weather.asked).toEqual([`${SEARCH}?name=${name}&count=1&language=en&format=json`]);
  }
});

test("a name that is not a city, or too long, asks nothing and says so", () => {
  const cases: [string, string, string][] = [
    ["B", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["Paris/../v1?x=1&y", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["Berlin‮", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["Ber​lin", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["<script>", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["-Berlin", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["\ud800Berlin", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["Berlin 😀", "Not a city name", "Type the name of a city in its settings, in letters"],
    ["B".repeat(65), "City name too long", "Type a city of 64 characters at most in its settings"],
    [
      "Llanfairpwllgwyngyll ".repeat(12),
      "City name too long",
      "Type a city of 64 characters at most in its settings",
    ],
  ];
  for (const [city, value, subtitle] of cases) {
    const weather = host();
    expect(weather.indicator({ settings: { city } })).toEqual({ label: "Weather", value });
    const panel = weather.panel({ settings: { city } });
    expect(panel.subtitle).toBe(subtitle);
    expect(chips(panel)).toEqual([value]);
    expect(weather.asked).toEqual([]);
  }
});

test("the name of a place that reorders, hides or runs long is made plain and cut", () => {
  const cases: [unknown, unknown, string][] = [
    ["‮Berlin\u0000⁦", "Deutsch​land", "Berlin, Deutsch land"],
    ["Zürich", "Schweiz", "Zürich, Schweiz"],
    ["Москва", "Россия", "52.52, 13.41"],
    ["Tokyo", "日本", "Tokyo"],
    ["Berlin", "Berlin", "Berlin"],
    [7, ["Deutschland"], "52.52, 13.41"],
    ["L".repeat(5000), "D".repeat(5000), `${"L".repeat(60)}, ${"D".repeat(60)}`],
  ];
  for (const [name, country, title] of cases) {
    const body = JSON.stringify({
      results: [{ name, country, latitude: 52.52437, longitude: 13.41053 }],
    });
    const panel = locating(body).panel({ settings: CITY });
    expect(panel.subtitle).toBe(title);
    expectPlain(panel);
  }
});

test("absurd numbers, dates and times are left out and never fail the answer", () => {
  const absurd = reading((document) => {
    document.current = {
      temperature_2m: 1e9,
      apparent_temperature: "12",
      weather_code: 1000,
      wind_speed_10m: -4,
    };
    document.daily = {
      time: ["2026-12-02", "2026-13-40", "yesterday", "2026-12-05", "2026-12-06"],
      weather_code: [4, "3", null, 3, 0],
      temperature_2m_max: [123456789, -500, 20, 6.2, 9],
      temperature_2m_min: [null, 5, 10, -1e3, 1],
      precipitation_probability_max: [140, -1, 50.4, 50.4, 1],
      sunrise: ["2026-12-02T25:00", 7],
      sunset: ["2026-12-02T15:55:00"],
    };
  });
  const weather = forecasting(absurd.replace("123456789", "1e400"));

  expect(weather.indicator({ settings: CITY })).toEqual({ label: "Weather", value: "No reading" });
  const panel = weather.panel({ settings: CITY });
  expect(panel.blocks?.[0]).toEqual({
    block: "rows",
    rows: [
      {
        title: "Saturday",
        subtitle: "Overcast, 50% chance of precipitation",
        value: "High 6°C",
      },
    ],
  });
  expect(panel.blocks).toHaveLength(3);
  expectPlain(panel);
});

test("a reading with nothing to show says so under the attribution", () => {
  const empty = reading((document) => {
    document.current = { temperature_2m: null, weather_code: null };
    document.daily = { time: ["2026-12-02"], weather_code: [null] };
  });
  const panel = forecasting(empty).panel({ settings: CITY });

  expect(chips(panel)).toEqual(["No reading", "Location data by GeoNames"]);
});

test("an unknown code alone leaves the temperature, and a known one alone the word", () => {
  const unknown = reading((document) => {
    document.current = { temperature_2m: 18.4, weather_code: 42 };
  });
  const wordOnly = reading((document) => {
    document.current = { temperature_2m: null, weather_code: 95 };
  });

  expect(forecasting(unknown).indicator({ settings: CITY }).value).toBe("18°");
  expect(now(forecasting(unknown).panel({ settings: CITY }))).toEqual({
    title: "Now",
    subtitle: "Unknown conditions",
    value: "18°C",
  });
  expect(forecasting(wordOnly).indicator({ settings: CITY }).value).toBe("Storm");
  expect(now(forecasting(wordOnly).panel({ settings: CITY }))).toEqual({
    title: "Now",
    subtitle: "Thunderstorm",
  });
});

test("every code of the documentation has a word and a description", () => {
  const codes = [0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 71, 73, 75, 77];
  const more = [80, 81, 82, 85, 86, 95, 96, 97, 99];
  for (const code of [...codes, ...more]) {
    const body = reading((document) => {
      document.current = { temperature_2m: -0.4, weather_code: code };
    });
    const weather = forecasting(body);
    const value = weather.indicator({ settings: CITY }).value;
    expect(value).toMatch(/^0° [A-Z][a-z]+( [a-z]+)?$/);
    expect(value.length).toBeLessThanOrEqual(32);
    expect(now(weather.panel({ settings: CITY }))?.subtitle).not.toBe("Unknown conditions");
  }
});

test("an answer broken, of the wrong shape, huge, limited or down leaves it answering", () => {
  const cases: [number, string, string][] = [
    [200, '{"current":{', "Unreadable"],
    [200, "", "Unreadable"],
    [200, "[]", "Unreadable"],
    [200, "null", "Unreadable"],
    [200, "<html>down</html>", "Unreadable"],
    [200, `{"a":"${"x".repeat(LARGE_BODY_SIZE)}"}`, "Unreadable"],
    [200, `${"[".repeat(5000)}${"]".repeat(5000)}`, "Unreadable"],
    [400, '{"error":true,"reason":"Latitude must be in range of -90 to 90"}', "Unreachable"],
    [429, '{"error":true,"reason":"Minutely API request limit exceeded"}', "Rate limited"],
    [500, "", "Unreachable"],
    [503, "<html>down</html>", "Unreachable"],
    [301, "", "Unreachable"],
  ];
  for (const [status, body, value] of cases) {
    for (const weather of [forecasting(body, status), locating(body, status)]) {
      expect(weather.indicator({ settings: CITY })).toEqual({ label: "Weather", value });
      const panel = weather.panel({ settings: CITY, seconds: 0 });
      expect(chips(panel)).toEqual([value]);
      expectPlain(panel);
    }
  }
});

test("a forecast of the wrong shape is unreadable", () => {
  const bodies = ['{"current":[],"daily":"x"}', '{"current":7,"daily":{"time":"x"}}', "{}"];
  for (const body of bodies) {
    expect(forecasting(body).indicator({ settings: CITY }).value).toBe("Unreadable");
  }
});

test("a place without coordinates in range is unreadable", () => {
  const bodies = [
    '{"results":[{"name":"Berlin","latitude":95,"longitude":13.4}]}',
    '{"results":[{"name":"Berlin","latitude":52.5,"longitude":"13.4"}]}',
    '{"results":[{"name":"Berlin"}]}',
    '{"results":[null]}',
    '{"results":"Berlin"}',
  ];
  for (const body of bodies) {
    expect(locating(body).indicator({ settings: CITY }).value).toBe("Unreadable");
  }
});

test("a server that cannot be reached is said plainly and not asked again for five minutes", () => {
  const weather = new Host(new Map());

  expect(weather.indicator({ settings: CITY, seconds: 0 })).toEqual({
    label: "Weather",
    value: "Unreachable",
  });
  expect(weather.panel({ settings: CITY, seconds: 299 }).subtitle).toBe(
    "Open-Meteo could not be reached",
  );
  weather.indicator({ settings: CITY, seconds: 300 });

  expect(weather.asked).toEqual([BERLIN, BERLIN]);
});

test("after a rate limit it asks nothing for fifteen minutes", () => {
  const weather = forecasting("", 429);

  expect(weather.indicator({ settings: CITY, seconds: 1000 }).value).toBe("Rate limited");
  expect(weather.panel({ settings: CITY, seconds: 1100 }).subtitle).toBe(
    "Open-Meteo asked to wait, it reads again in a few minutes",
  );
  weather.indicator({ settings: CITY, seconds: 1899 });
  weather.indicator({ settings: CITY, seconds: 1900 });

  expect(weather.asked).toEqual([BERLIN, CELSIUS, CELSIUS]);
});
