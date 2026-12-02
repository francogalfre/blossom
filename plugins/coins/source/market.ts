import { Refusal, network, parse, text } from "@blossom/javascript";

import { isPlausibleChange, isPlausiblePrice } from "./price";

export const HOST = "api.coingecko.com";

const FOUND = 200;
const TOO_MANY_REQUESTS = 429;
const SYMBOL_LENGTH = 10;
const NAME_LENGTH = 64;

export interface Quote {
  symbol: string;
  name: string;
  price: number | null;
  change: number | null;
}

export type Market =
  | { kind: "read"; quotes: Map<string, Quote> }
  | { kind: "notGranted" }
  | { kind: "limited" }
  | { kind: "unreachable" }
  | { kind: "unreadable" };

export function address(coins: string[], currency: string): string {
  return `https://${HOST}/api/v3/coins/markets?vs_currency=${currency}&ids=${coins.join(",")}`;
}

export function read(coins: string[], currency: string): Market {
  const reply = network.get(address(coins, currency), { accept: "application/json" });
  if ("refused" in reply) {
    switch (reply.refused) {
      case Refusal.notGranted:
        return { kind: "notGranted" };
      case Refusal.tooLarge:
        return { kind: "unreadable" };
      default:
        return { kind: "unreachable" };
    }
  }
  if (reply.answered.status === TOO_MANY_REQUESTS) {
    return { kind: "limited" };
  }
  if (reply.answered.status !== FOUND) {
    return { kind: "unreachable" };
  }
  const items = parse(reply.answered.body);
  if (!Array.isArray(items)) {
    return { kind: "unreadable" };
  }
  const quotes = new Map<string, Quote>();
  for (const item of items as unknown[]) {
    const identifier = field(item, "id");
    if (typeof identifier === "string" && coins.includes(identifier) && !quotes.has(identifier)) {
      quotes.set(identifier, quoted(item, identifier));
    }
  }
  return { kind: "read", quotes };
}

function quoted(item: unknown, identifier: string): Quote {
  const symbol = field(item, "symbol");
  const name = field(item, "name");
  const price = field(item, "current_price");
  const change = field(item, "price_change_percentage_24h");
  return {
    symbol:
      (typeof symbol === "string" ? text.line(symbol, SYMBOL_LENGTH) : null)?.toUpperCase() ??
      identifier.toUpperCase(),
    name: (typeof name === "string" ? text.line(name, NAME_LENGTH) : null) ?? identifier,
    price: isPlausiblePrice(price) ? price : null,
    change: isPlausibleChange(change) ? change : null,
  };
}

function field(value: unknown, name: string): unknown {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return undefined;
  }
  return Object.hasOwn(value, name) ? (value as Record<string, unknown>)[name] : undefined;
}
