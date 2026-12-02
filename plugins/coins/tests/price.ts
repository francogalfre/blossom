import { expect, test } from "bun:test";

import { changed, compact, full, isPlausibleChange, isPlausiblePrice } from "../source/price";

test("a compact price keeps three significant digits and a unit past a thousand", () => {
  const cases: [number, string][] = [
    [97234.12, "97.2k"],
    [3412.5, "3.41k"],
    [187.43, "187"],
    [12.345, "12.3"],
    [1, "1.00"],
    [0.5, "0.500"],
    [0.0123456, "0.0123"],
    [0.00001234, "0.0000123"],
    [1.234e-10, "0.000000000123"],
    [999.6, "1.00k"],
    [999_960, "1.00M"],
    [1_234_567_890, "1.23B"],
    [987_654_321_000_000, "988T"],
  ];
  for (const [value, shown] of cases) {
    expect(compact(value)).toBe(shown);
  }
});

test("a full price has thousands, two decimals from one, and four significant digits below", () => {
  const cases: [number, string][] = [
    [97234.12, "97,234.12"],
    [3412.5, "3,412.50"],
    [187.43, "187.43"],
    [1, "1.00"],
    [0.99996, "1.00"],
    [0.5, "0.5000"],
    [0.1234567, "0.1235"],
    [0.00001234, "0.00001234"],
    [1.234e-12, "0.000000000001234"],
    [1_234_567.891, "1,234,567.89"],
    [999_999_999_999_999, "999,999,999,999,999.00"],
  ];
  for (const [value, shown] of cases) {
    expect(full(value)).toBe(shown);
  }
});

test("a change says its direction with an arrow and keeps one decimal", () => {
  expect(changed(1.79915)).toEqual({ text: "▲1.8%", direction: "rise" });
  expect(changed(-0.41466)).toEqual({ text: "▼0.4%", direction: "fall" });
  expect(changed(0.04)).toEqual({ text: "0.0%", direction: "flat" });
  expect(changed(-0.04)).toEqual({ text: "0.0%", direction: "flat" });
  expect(changed(0)).toEqual({ text: "0.0%", direction: "flat" });
  expect(changed(123.45)).toEqual({ text: "▲123.5%", direction: "rise" });
  expect(changed(999.96)).toEqual({ text: "▲1.00k%", direction: "rise" });
  expect(changed(-99.99)).toEqual({ text: "▼100.0%", direction: "fall" });
  expect(changed(54321)).toEqual({ text: "▲54.3k%", direction: "rise" });
});

test("absurd prices and changes are not numbers to show", () => {
  for (const value of [0, -1, Number.NaN, Infinity, -Infinity, 1e15, 1e300, 1e-13, "1", null]) {
    expect(isPlausiblePrice(value)).toBe(false);
  }
  for (const value of [1e-12, 0.5, 97234.12, 999_999_999_999_999]) {
    expect(isPlausiblePrice(value)).toBe(true);
  }
  for (const value of [-100, -150, 1e6 + 1, Number.NaN, Infinity, "1.8", null]) {
    expect(isPlausibleChange(value)).toBe(false);
  }
  for (const value of [-99.99, 0, 1.8, 1e6]) {
    expect(isPlausibleChange(value)).toBe(true);
  }
});
