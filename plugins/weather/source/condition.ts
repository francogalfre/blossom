export interface Condition {
  word: string;
  description: string;
}

const CONDITIONS = new Map<unknown, Condition>([
  [0, { word: "Clear", description: "Clear sky" }],
  [1, { word: "Clear", description: "Mainly clear" }],
  [2, { word: "Partly cloudy", description: "Partly cloudy" }],
  [3, { word: "Overcast", description: "Overcast" }],
  [45, { word: "Fog", description: "Fog" }],
  [48, { word: "Fog", description: "Depositing rime fog" }],
  [51, { word: "Drizzle", description: "Light drizzle" }],
  [53, { word: "Drizzle", description: "Moderate drizzle" }],
  [55, { word: "Drizzle", description: "Dense drizzle" }],
  [56, { word: "Drizzle", description: "Light freezing drizzle" }],
  [57, { word: "Drizzle", description: "Dense freezing drizzle" }],
  [61, { word: "Rain", description: "Slight rain" }],
  [63, { word: "Rain", description: "Moderate rain" }],
  [65, { word: "Rain", description: "Heavy rain" }],
  [66, { word: "Freezing rain", description: "Light freezing rain" }],
  [67, { word: "Freezing rain", description: "Heavy freezing rain" }],
  [71, { word: "Snow", description: "Slight snowfall" }],
  [73, { word: "Snow", description: "Moderate snowfall" }],
  [75, { word: "Snow", description: "Heavy snowfall" }],
  [77, { word: "Snow", description: "Snow grains" }],
  [80, { word: "Showers", description: "Slight rain showers" }],
  [81, { word: "Showers", description: "Moderate rain showers" }],
  [82, { word: "Showers", description: "Violent rain showers" }],
  [85, { word: "Snow", description: "Slight snow showers" }],
  [86, { word: "Snow", description: "Heavy snow showers" }],
  [95, { word: "Storm", description: "Thunderstorm" }],
  [96, { word: "Storm", description: "Thunderstorm with slight hail" }],
  [97, { word: "Storm", description: "Heavy thunderstorm" }],
  [99, { word: "Storm", description: "Thunderstorm with heavy hail" }],
]);

export function conditionOf(code: unknown): Condition | null {
  return CONDITIONS.get(code) ?? null;
}
