export const LOWEST_PRICE = 1e-12;
export const HIGHEST_PRICE = 1e15;
const LOWEST_CHANGE = -100;
const HIGHEST_CHANGE = 1e6;
const UNITS = ["", "k", "M", "B", "T"];
const THOUSAND = 1000;
const COMPACT_DIGITS = 3;
const SMALL_DIGITS = 4;
const CENTS = 2;
const CHANGE_DECIMALS = 1;
const RISE = "▲";
const FALL = "▼";
const GROUPS = /\B(?=(\d{3})+(?!\d))/g;

export type Direction = "rise" | "fall" | "flat";

export interface Change {
  text: string;
  direction: Direction;
}

export function isPlausiblePrice(value: unknown): value is number {
  return typeof value === "number" && value >= LOWEST_PRICE && value < HIGHEST_PRICE;
}

export function isPlausibleChange(value: unknown): value is number {
  return typeof value === "number" && value > LOWEST_CHANGE && value <= HIGHEST_CHANGE;
}

export function compact(value: number): string {
  const rounded = roundedTo(value, COMPACT_DIGITS);
  if (rounded < THOUSAND) {
    return significant(rounded, COMPACT_DIGITS);
  }
  const unit = Math.min(Math.floor(exponentOf(rounded) / 3), UNITS.length - 1);
  const scaled = roundedTo(rounded / THOUSAND ** unit, COMPACT_DIGITS);
  return `${significant(scaled, COMPACT_DIGITS)}${UNITS[unit] ?? ""}`;
}

export function full(value: number): string {
  const rounded = roundedTo(value, SMALL_DIGITS);
  if (rounded < 1) {
    return significant(rounded, SMALL_DIGITS);
  }
  const [whole = "", cents = ""] = value.toFixed(CENTS).split(".");
  return `${whole.replace(GROUPS, ",")}.${cents}`;
}

export function changed(percent: number): Change {
  const magnitude = Math.abs(percent);
  const shown =
    roundedTo(magnitude, COMPACT_DIGITS + 1) < THOUSAND
      ? magnitude.toFixed(CHANGE_DECIMALS)
      : compact(magnitude);
  if (Number(shown) === 0) {
    return { text: `${shown}%`, direction: "flat" };
  }
  return percent > 0
    ? { text: `${RISE}${shown}%`, direction: "rise" }
    : { text: `${FALL}${shown}%`, direction: "fall" };
}

function roundedTo(value: number, digits: number): number {
  return Number(value.toPrecision(digits));
}

function significant(rounded: number, digits: number): string {
  const decimals = Math.max(0, digits - 1 - exponentOf(rounded));
  return rounded.toFixed(decimals);
}

function exponentOf(value: number): number {
  const [, exponent = "0"] = value.toExponential().split("e");
  return Number(exponent);
}
