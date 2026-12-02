import {
  type Block,
  CONTRACT_VERSION,
  IndicatorLimits,
  type Indicator,
  type Panel,
  type Plugin,
  type Row,
  StageStatus,
  clock,
} from "@blossom/javascript";

import { type Choice, SETTINGS, chosen } from "./choice";
import { HOST, type Market, type Quote, read } from "./market";
import { type Direction, changed, compact, full } from "./price";

const NAME = "Coins";
const FRESH_SECONDS = 60;
const LIMITED_SECONDS = 5 * 60;
const NO_COINS = "No coins chosen";
const ATTRIBUTION = "Data provided by CoinGecko";
const STATUSES: Record<Direction, StageStatus | null> = {
  rise: StageStatus.completed,
  fall: StageStatus.failed,
  flat: null,
};

interface Remembered {
  key: string;
  seconds: number;
  market: Market;
}

export function coins(): Plugin {
  let remembered: Remembered | null = null;
  let limitedSince: number | null = null;

  function looked(choice: Choice): Market {
    const now = clock.now();
    const seconds = "answered" in now ? now.answered.seconds : null;
    const key = `${choice.currency} ${choice.coins.join(",")}`;
    if (isWithin(limitedSince, seconds, LIMITED_SECONDS)) {
      return { kind: "limited" };
    }
    if (remembered?.key === key && isWithin(remembered.seconds, seconds, FRESH_SECONDS)) {
      return remembered.market;
    }
    const market = read(choice.coins, choice.currency);
    limitedSince = market.kind === "limited" ? seconds : null;
    remembered = market.kind === "read" && seconds !== null ? { key, seconds, market } : null;
    return market;
  }

  function indicated(): Indicator {
    const choice = chosen();
    const [first] = choice.coins;
    if (first === undefined) {
      return said(NO_COINS);
    }
    const market = looked(choice);
    if (market.kind !== "read") {
      return said(unable(market));
    }
    const quote = market.quotes.get(first);
    if (quote === undefined) {
      return said("First coin not found");
    }
    if (quote.price === null) {
      return said(fitted([`${quote.symbol} has no price`, "No price"]));
    }
    const price = compact(quote.price);
    const change = quote.change === null ? null : changed(quote.change).text;
    return said(
      fitted([
        change === null ? `${quote.symbol} ${price}` : `${quote.symbol} ${price} ${change}`,
        `${quote.symbol} ${price}`,
        price,
      ]),
    );
  }

  function shown(): Panel {
    const choice = chosen();
    const notes = choice.notes.map((label) => ({ label }));
    if (choice.coins.length === 0) {
      return {
        title: NAME,
        subtitle: "Choose coins in its settings",
        blocks: [{ block: "chips", chips: [{ label: NO_COINS }, ...notes] }],
      };
    }
    const market = looked(choice);
    if (market.kind !== "read") {
      return {
        title: NAME,
        subtitle: reason(market),
        blocks: [{ block: "chips", chips: [{ label: unable(market) }, ...notes] }],
      };
    }
    const currency = choice.currency.toUpperCase();
    const rows = choice.coins.map((coin) => row(coin, market.quotes.get(coin), currency));
    const blocks: Block[] = [{ block: "rows", rows }];
    if (notes.length > 0) {
      blocks.push({ block: "chips", chips: notes });
    }
    return {
      title: NAME,
      subtitle: `${ATTRIBUTION}, in ${currency}, with the change over 24 hours`,
      blocks,
    };
  }

  return {
    describe: () => ({
      contractVersion: CONTRACT_VERSION,
      displayName: NAME,
      contributions: { indicator: true, panel: true },
      permissions: { network: { hosts: [HOST] } },
      settings: SETTINGS,
    }),
    indicator: indicated,
    panel: shown,
  };
}

function row(coin: string, quote: Quote | undefined, currency: string): Row {
  if (quote === undefined) {
    return {
      title: coin,
      subtitle: "Not found on CoinGecko",
      status: StageStatus.skipped,
    };
  }
  if (quote.price === null) {
    return { title: quote.symbol, subtitle: quote.name, value: "No price" };
  }
  const price = `${full(quote.price)} ${currency}`;
  if (quote.change === null) {
    return { title: quote.symbol, subtitle: quote.name, value: price };
  }
  const change = changed(quote.change);
  return {
    title: quote.symbol,
    subtitle: quote.name,
    value: `${price} ${change.text}`,
    status: STATUSES[change.direction],
  };
}

function isWithin(since: number | null, seconds: number | null, span: number): boolean {
  return since !== null && seconds !== null && seconds >= since && seconds - since < span;
}

function said(value: string): Indicator {
  return { label: NAME, value };
}

function fitted(candidates: string[]): string {
  return (
    candidates.find((candidate) => candidate.length <= IndicatorLimits.maximumValueLength) ??
    "No price"
  );
}

function unable(market: Exclude<Market, { kind: "read" }>): string {
  switch (market.kind) {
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

function reason(market: Exclude<Market, { kind: "read" }>): string {
  switch (market.kind) {
    case "notGranted":
      return "Turn on its network in Settings to read prices";
    case "limited":
      return "CoinGecko asked to wait, it reads again in a few minutes";
    case "unreachable":
      return "CoinGecko could not be reached";
    case "unreadable":
      return "The answer of CoinGecko could not be read";
  }
}
