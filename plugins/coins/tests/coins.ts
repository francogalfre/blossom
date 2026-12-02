import { readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, test } from "bun:test";

import type { Panel, Row } from "@blossom/javascript";

import { type Answer, Host } from "./host";

const MARKETS = "https://api.coingecko.com/api/v3/coins/markets";
const DEFAULT = `${MARKETS}?vs_currency=usd&ids=bitcoin,ethereum,solana`;
const RECORDED = readFileSync(join(import.meta.dir, "..", "fixtures", "markets.json"), "utf8");
const PLAIN = /^[\x20-\x7e▲▼]+$/;
const LARGE_BODY_SIZE = 2 * 1024 * 1024;

function host(answers: [string, Answer][] = [[DEFAULT, { status: 200, body: RECORDED }]]): Host {
  return new Host(new Map(answers));
}

function answering(body: string, status = 200): Host {
  return host([[DEFAULT, { status, body }]]);
}

function rows(panel: Panel): Row[] {
  const [block] = panel.blocks ?? [];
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

test("it asks for one host of the network and two settings, and nothing else", () => {
  expect(host().describe()).toEqual({
    contractVersion: 1,
    displayName: "Coins",
    contributions: { indicator: true, panel: true },
    permissions: { network: { hosts: ["api.coingecko.com"] } },
    settings: [
      {
        key: "coins",
        title: "Coins",
        help: "Up to 10 CoinGecko identifiers, separated by commas",
        default: "bitcoin, ethereum, solana",
      },
      {
        key: "currency",
        title: "Currency",
        help: "The currency of the prices, such as usd, eur or btc",
        default: "usd",
      },
    ],
  });
});

test("without the network it reaches nothing and says what it needs", () => {
  const coins = host();

  expect(coins.indicator({ isGranted: false })).toEqual({
    label: "Coins",
    value: "Needs the network",
  });
  const panel = coins.panel({ isGranted: false });
  expect(panel.subtitle).toBe("Turn on its network in Settings to read prices");
  expect(chips(panel)).toEqual(["Needs the network"]);
  expect(coins.asked).toEqual([]);
});

test("the indicator shows the first coin, its compact price and its change", () => {
  const coins = host();

  expect(coins.indicator()).toEqual({ label: "Coins", value: "BTC 97.2k ▲1.8%" });
  expect(coins.asked).toEqual([DEFAULT]);
});

test("the panel has a row per coin in the order chosen, with its state, and the attribution", () => {
  const coins = host();
  const panel = coins.panel();

  expect(panel.title).toBe("Coins");
  expect(panel.subtitle).toBe("Data provided by CoinGecko, in USD, with the change over 24 hours");
  expect(rows(panel)).toEqual([
    {
      title: "BTC",
      subtitle: "Bitcoin",
      value: "97,234.12 USD ▲1.8%",
      status: "completed",
    },
    {
      title: "ETH",
      subtitle: "Ethereum",
      value: "3,412.50 USD ▼0.4%",
      status: "failed",
    },
    { title: "SOL", subtitle: "Solana", value: "187.43 USD 0.0%", status: null },
  ]);
  expect(panel.blocks).toHaveLength(1);
});

test("it reads again only once a minute has passed or the choice changed", () => {
  const coins = host([
    [DEFAULT, { status: 200, body: RECORDED }],
    [`${MARKETS}?vs_currency=eur&ids=bitcoin`, { status: 200, body: RECORDED }],
  ]);
  const euros = { coins: "bitcoin", currency: "eur" };

  coins.indicator({ seconds: 1000 });
  coins.panel({ seconds: 1059 });
  coins.indicator({ seconds: 1060 });
  coins.panel({ seconds: 1061, settings: euros });
  coins.panel({ seconds: 1062, settings: euros });
  coins.indicator({ seconds: 900 });

  expect(coins.asked).toEqual([
    DEFAULT,
    DEFAULT,
    `${MARKETS}?vs_currency=eur&ids=bitcoin`,
    DEFAULT,
  ]);
});

test("a list typed loosely keeps the valid identifiers once, in order, and says what it left", () => {
  const typed = " Bitcoin ,,ethereum, BITCOIN , ,bit coin, sol$ana, solana ";
  const url = `${MARKETS}?vs_currency=usd&ids=bitcoin,ethereum,solana`;
  const coins = host([[url, { status: 200, body: RECORDED }]]);
  const panel = coins.panel({ settings: { coins: typed } });

  expect(rows(panel).map((row) => row.title)).toEqual(["BTC", "ETH", "SOL"]);
  expect(chips(panel)).toEqual(["Not an identifier, ignored: bit coin and 1 more"]);
  expect(coins.asked).toEqual([url]);
});

test("too many coins are cut to ten, and it says so", () => {
  const many = Array.from({ length: 14 }, (_, index) => `coin${index}`);
  const url = `${MARKETS}?vs_currency=usd&ids=${many.slice(0, 10).join(",")}`;
  const coins = host([[url, { status: 200, body: "[]" }]]);
  const panel = coins.panel({ settings: { coins: many.join(",") } });

  expect(rows(panel)).toHaveLength(10);
  expect(chips(panel)).toEqual(["Only the first 10 coins are shown"]);
  expect(coins.asked).toEqual([url]);
});

test("an identifier CoinGecko does not know is a row that says it was not found", () => {
  const url = `${MARKETS}?vs_currency=usd&ids=nocoin,bitcoin`;
  const coins = host([[url, { status: 200, body: RECORDED }]]);
  const settings = { coins: "nocoin, bitcoin" };

  expect(coins.indicator({ settings })).toEqual({ label: "Coins", value: "First coin not found" });
  expect(rows(coins.panel({ settings }))[0]).toEqual({
    title: "nocoin",
    subtitle: "Not found on CoinGecko",
    status: "skipped",
  });
});

test("a list with nothing to read asks nothing and says so", () => {
  const coins = host();
  const settings = { coins: " , ,%%%" };

  expect(coins.indicator({ settings })).toEqual({ label: "Coins", value: "No coins chosen" });
  const panel = coins.panel({ settings });
  expect(panel.subtitle).toBe("Choose coins in its settings");
  expect(chips(panel)).toEqual(["No coins chosen", "Not an identifier, ignored: %%%"]);
  expect(coins.asked).toEqual([]);
});

test("an unknown currency falls back to usd and says so, made plain", () => {
  const coins = host();
  const panel = coins.panel({ settings: { currency: " D‮ogecoin\u0007 " } });

  expect(rows(panel)).toHaveLength(3);
  expect(chips(panel)).toEqual(["Unknown currency d ogecoin, shown in USD"]);
  expect(coins.asked).toEqual([DEFAULT]);
  expectPlain(panel);
});

test("a known currency is asked for and shown in capitals", () => {
  const url = `${MARKETS}?vs_currency=sats&ids=bitcoin`;
  const coins = host([[url, { status: 200, body: RECORDED }]]);
  const panel = coins.panel({ settings: { coins: "bitcoin", currency: "SATS" } });

  expect(rows(panel)[0]?.value).toBe("97,234.12 SATS ▲1.8%");
  expect(panel.subtitle).toBe("Data provided by CoinGecko, in SATS, with the change over 24 hours");
});

test("absurd numbers are left out of a row and never fail the answer", () => {
  const bodies: [string, string][] = [
    ['{"current_price":-5,"price_change_percentage_24h":1}', "No price"],
    ['{"current_price":0,"price_change_percentage_24h":1}', "No price"],
    ['{"current_price":"97000","price_change_percentage_24h":1}', "No price"],
    ['{"current_price":1e400,"price_change_percentage_24h":1}', "No price"],
    ['{"current_price":null}', "No price"],
    ['{"current_price":12.5,"price_change_percentage_24h":-180}', "12.50 USD"],
    ['{"current_price":12.5,"price_change_percentage_24h":1e9}', "12.50 USD"],
    ['{"current_price":12.5,"price_change_percentage_24h":"NaN"}', "12.50 USD"],
    ['{"current_price":1e-15,"price_change_percentage_24h":1}', "No price"],
  ];
  for (const [fields, value] of bodies) {
    const body = `[{"id":"bitcoin","symbol":"btc","name":"Bitcoin",${fields.slice(1)}]`;
    const panel = answering(body).panel();
    expect(rows(panel)[0]).toMatchObject({ title: "BTC", value });
    expectPlain(panel);
  }
  expect(answering('[{"id":"bitcoin","symbol":"btc","current_price":-1}]').indicator()).toEqual({
    label: "Coins",
    value: "BTC has no price",
  });
});

test("names and symbols that reorder, hide or run long are made plain and cut", () => {
  const long = "L".repeat(5000);
  const body = JSON.stringify([
    {
      id: "bitcoin",
      symbol: "‮btc\u0000\u001b[31m",
      name: `⁦Bit​coin⁩ 😀 café ${long}`,
      current_price: 97234.12,
      price_change_percentage_24h: 1.8,
    },
    { id: "ethereum", symbol: "​ ", name: "­", current_price: 3412.5 },
    { id: "solana", symbol: 7, name: ["Solana"], current_price: 187.43 },
  ]);
  const coins = answering(body);
  const panel = coins.panel();

  expect(rows(panel).map((row) => [row.title, row.subtitle])).toEqual([
    ["BTC [31M", `Bit coin cafe ${"L".repeat(50)}`],
    ["ETHEREUM", "ethereum"],
    ["SOLANA", "solana"],
  ]);
  expect(coins.indicator()).toEqual({ label: "Coins", value: "BTC [31M 97.2k ▲1.8%" });
  expectPlain(panel);
});

test("an answer broken, of the wrong shape, huge, limited or down leaves it answering", () => {
  const cases: [number, string, string][] = [
    [200, '[{"id":"bitcoin",', "Unreadable"],
    [200, '{"error":"invalid vs_currency"}', "Unreadable"],
    [200, "", "Unreadable"],
    [200, "<html>down</html>", "Unreadable"],
    [200, `[${'"x",'.repeat(LARGE_BODY_SIZE / 4)}"x"]`, "Unreadable"],
    [429, '{"status":{"error_code":429}}', "Rate limited"],
    [503, "<html>down</html>", "Unreachable"],
    [301, "", "Unreachable"],
  ];
  for (const [status, body, value] of cases) {
    const coins = answering(body, status);
    expect(coins.indicator()).toEqual({ label: "Coins", value });
    expect(chips(coins.panel())).toEqual([value]);
  }
  const items = answering('[null, 1, "bitcoin", [], {"id":7}, {"id":"bitcoin"}]').panel();
  expect(rows(items).map((row) => row.value ?? row.subtitle)).toEqual([
    "No price",
    "Not found on CoinGecko",
    "Not found on CoinGecko",
  ]);
});

test("a server that cannot be reached is said plainly", () => {
  const coins = host([]);

  expect(coins.indicator()).toEqual({ label: "Coins", value: "Unreachable" });
  expect(coins.panel().subtitle).toBe("CoinGecko could not be reached");
});

test("after a rate limit it asks nothing for five minutes", () => {
  const coins = answering("", 429);

  expect(coins.indicator({ seconds: 1000 })).toEqual({ label: "Coins", value: "Rate limited" });
  expect(coins.panel({ seconds: 1100 }).subtitle).toBe(
    "CoinGecko asked to wait, it reads again in a few minutes",
  );
  coins.indicator({ seconds: 1299 });
  coins.indicator({ seconds: 1300 });
  coins.indicator({ seconds: 1301 });
  coins.indicator({ seconds: 900 });

  expect(coins.asked).toEqual([DEFAULT, DEFAULT, DEFAULT]);
});

test("the first coin listed twice in the answer keeps its first entry", () => {
  const body = JSON.stringify([
    { id: "bitcoin", symbol: "btc", current_price: 1, price_change_percentage_24h: -2 },
    { id: "bitcoin", symbol: "fake", current_price: 2 },
    { id: "dogecoin", symbol: "doge", current_price: 3 },
  ]);

  expect(answering(body).indicator()).toEqual({ label: "Coins", value: "BTC 1.00 ▼2.0%" });
});
