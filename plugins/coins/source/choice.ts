import { type Setting, settings, text } from "@blossom/javascript";

export const MAXIMUM_COINS = 10;
export const DEFAULT_COINS = "bitcoin, ethereum, solana";
export const DEFAULT_CURRENCY = "usd";

const COINS_KEY = "coins";
const CURRENCY_KEY = "currency";
const SEPARATOR = ",";
const IDENTIFIER = /^[a-z0-9]([a-z0-9._-]{0,62}[a-z0-9])?$/;
const SHOWN_ENTRY_LENGTH = 32;
const SUPPORTED_CURRENCIES = new Set([
  "btc",
  "eth",
  "ltc",
  "bch",
  "bnb",
  "eos",
  "xrp",
  "xlm",
  "link",
  "dot",
  "yfi",
  "sol",
  "usd",
  "aed",
  "ars",
  "aud",
  "bdt",
  "bhd",
  "bmd",
  "brl",
  "cad",
  "chf",
  "clp",
  "cny",
  "czk",
  "dkk",
  "eur",
  "gbp",
  "gel",
  "hkd",
  "huf",
  "idr",
  "ils",
  "inr",
  "jpy",
  "krw",
  "kwd",
  "lkr",
  "mmk",
  "mxn",
  "myr",
  "ngn",
  "nok",
  "nzd",
  "php",
  "pkr",
  "pln",
  "rub",
  "sar",
  "sek",
  "sgd",
  "thb",
  "try",
  "twd",
  "uah",
  "vef",
  "vnd",
  "zar",
  "xdr",
  "xag",
  "xau",
  "bits",
  "sats",
]);

export const SETTINGS: Setting[] = [
  {
    key: COINS_KEY,
    title: "Coins",
    help: `Up to ${MAXIMUM_COINS} CoinGecko identifiers, separated by commas`,
    default: DEFAULT_COINS,
  },
  {
    key: CURRENCY_KEY,
    title: "Currency",
    help: "The currency of the prices, such as usd, eur or btc",
    default: DEFAULT_CURRENCY,
  },
];

export interface Choice {
  coins: string[];
  currency: string;
  notes: string[];
}

export function chosen(): Choice {
  const reply = settings.values();
  const values = "answered" in reply ? reply.answered : {};
  const notes: string[] = [];
  const coins = coinsOf(values[COINS_KEY] ?? DEFAULT_COINS, notes);
  const currency = currencyOf(values[CURRENCY_KEY] ?? DEFAULT_CURRENCY, notes);
  return { coins, currency, notes };
}

function coinsOf(value: string, notes: string[]): string[] {
  const entries = value
    .split(SEPARATOR)
    .map((entry) => entry.trim().toLowerCase())
    .filter((entry) => entry.length > 0);
  const identifiers = [...new Set(entries.filter((entry) => IDENTIFIER.test(entry)))];
  const ignored = entries.filter((entry) => !IDENTIFIER.test(entry));
  const [first] = ignored;
  if (first !== undefined) {
    const shown = text.line(first, SHOWN_ENTRY_LENGTH) ?? "an entry";
    const more = ignored.length > 1 ? ` and ${ignored.length - 1} more` : "";
    notes.push(`Not an identifier, ignored: ${shown}${more}`);
  }
  if (identifiers.length > MAXIMUM_COINS) {
    notes.push(`Only the first ${MAXIMUM_COINS} coins are shown`);
  }
  return identifiers.slice(0, MAXIMUM_COINS);
}

function currencyOf(value: string, notes: string[]): string {
  const currency = value.trim().toLowerCase();
  if (SUPPORTED_CURRENCIES.has(currency)) {
    return currency;
  }
  const shown = text.line(currency, SHOWN_ENTRY_LENGTH) ?? "an empty one";
  notes.push(`Unknown currency ${shown}, shown in ${DEFAULT_CURRENCY.toUpperCase()}`);
  return DEFAULT_CURRENCY;
}
