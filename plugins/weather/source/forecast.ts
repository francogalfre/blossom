import { type Failure, fetched, field, within } from "./answer";
import type { Unit } from "./choice";
import { type Condition, conditionOf } from "./condition";
import type { Place } from "./place";

export const FORECAST_HOST = "api.open-meteo.com";
const FORECAST_DAYS = 4;

const CURRENT = ["temperature_2m", "apparent_temperature", "weather_code", "wind_speed_10m"];
const DAILY = [
  "weather_code",
  "temperature_2m_max",
  "temperature_2m_min",
  "precipitation_probability_max",
  "sunrise",
  "sunset",
];
const COORDINATE_DECIMALS = 4;
const DATE = /^(\d{4})-(\d{2})-(\d{2})$/;
const MOMENT = /^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):([0-5]\d)$/;
const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

export interface Day {
  weekday: string | null;
  condition: Condition | null;
  highest: number | null;
  lowest: number | null;
  precipitation: number | null;
  sunrise: string | null;
  sunset: string | null;
}

export interface Reading {
  temperature: number | null;
  feelsLike: number | null;
  condition: Condition | null;
  wind: number | null;
  days: Day[];
}

type Forecast = { kind: "read"; reading: Reading } | Failure;

function forecasting(place: Place, unit: Unit): string {
  const latitude = place.latitude.toFixed(COORDINATE_DECIMALS);
  const longitude = place.longitude.toFixed(COORDINATE_DECIMALS);
  return [
    `https://${FORECAST_HOST}/v1/forecast?latitude=${latitude}&longitude=${longitude}`,
    `current=${CURRENT.join(",")}`,
    `daily=${DAILY.join(",")}`,
    `timezone=auto&forecast_days=${FORECAST_DAYS}`,
    `temperature_unit=${unit.name}&wind_speed_unit=${unit.wind}`,
  ].join("&");
}

export function forecast(place: Place, unit: Unit): Forecast {
  const answer = fetched(forecasting(place, unit));
  if (answer.kind !== "answered") {
    return answer;
  }
  const current = field(answer.document, "current");
  const daily = field(answer.document, "daily");
  const temperature = (value: unknown) =>
    within(value, unit.lowestTemperature, unit.highestTemperature);
  const reading: Reading = {
    temperature: temperature(field(current, "temperature_2m")),
    feelsLike: temperature(field(current, "apparent_temperature")),
    condition: conditionOf(field(current, "weather_code")),
    wind: within(field(current, "wind_speed_10m"), 0, unit.fastestWind),
    days: days(daily, temperature),
  };
  if (reading.temperature === null && reading.condition === null && reading.days.length === 0) {
    return { kind: "unreadable" };
  }
  return { kind: "read", reading };
}

function days(daily: unknown, temperature: (value: unknown) => number | null): Day[] {
  const dates = field(daily, "time");
  if (!Array.isArray(dates)) {
    return [];
  }
  const column = (name: string, index: number): unknown => {
    const values = field(daily, name);
    return Array.isArray(values) ? (values as unknown[])[index] : undefined;
  };
  return (dates as unknown[]).slice(0, FORECAST_DAYS).map((date, index) => ({
    weekday: weekdayOf(date),
    condition: conditionOf(column("weather_code", index)),
    highest: temperature(column("temperature_2m_max", index)),
    lowest: temperature(column("temperature_2m_min", index)),
    precipitation: within(column("precipitation_probability_max", index), 0, 100),
    sunrise: timeOf(column("sunrise", index)),
    sunset: timeOf(column("sunset", index)),
  }));
}

function weekdayOf(value: unknown): string | null {
  const parts = typeof value === "string" ? DATE.exec(value) : null;
  if (parts === null) {
    return null;
  }
  const [year, month, day] = parts.slice(1).map(Number) as [number, number, number];
  const moment = new Date(Date.UTC(year, month - 1, day));
  const isReal =
    moment.getUTCFullYear() === year &&
    moment.getUTCMonth() === month - 1 &&
    moment.getUTCDate() === day;
  return isReal ? (WEEKDAYS[moment.getUTCDay()] ?? null) : null;
}

function timeOf(value: unknown): string | null {
  const parts = typeof value === "string" ? MOMENT.exec(value) : null;
  return parts === null ? null : `${parts[1]}:${parts[2]}`;
}
