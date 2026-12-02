# Coins

A Blossom plugin, written in TypeScript and run as JavaScript, that shows the price of a few cryptocurrencies the user chooses and how it changed over the last 24 hours, from the public API of CoinGecko. It sends no credential and reads nothing on the Mac.

| Contribution | What it shows |
|---|---|
| Indicator | `Coins` and the first coin of its list, its price in three significant digits and its change, such as `BTC 97.2k ▲1.8%`; or `Needs the network`, `Rate limited`, `Unreachable`, `Unreadable`, `No coins chosen`, `First coin not found` |
| Panel | A row per coin, in the order of its list: the symbol, the name, the price in the chosen currency and the change, such as `97,234.12 USD ▲1.8%`; under them a chip for each part of the settings it left out |

It has no command: its panel reads again when it opens, within the limits below.

The change is said by an arrow, `▲` for a rise and `▼` for a fall, and nothing when it rounds to `0.0%`. A row also has the state of a stage, so Blossom draws its icon: completed for a rise, failed for a fall, none when flat, and skipped for a coin CoinGecko does not know. The arrow says the same in words, so the color is never the only sign. The indicator carries no state: the contract gives it none.

Prices below 1 keep four significant digits, `0.00001234`; from 1 they have two decimals and commas between thousands, `1,234,567.89`. In the indicator a price keeps three significant digits with `k`, `M`, `B` or `T`, `97.2k`. A change keeps one decimal below 1 000 %, then three digits with `k`.

## What it asks for

The network, with exactly one host, `api.coingecko.com`, the public API of CoinGecko. Until it is turned on in the Plugins pane of settings it reaches nothing: the indicator says `Needs the network` and the panel says to turn it on. It asks for no file, no folder and no token.

It has two settings:

| Setting | Default | Holds |
|---|---|---|
| `coins` | `bitcoin, ethereum, solana` | Identifiers of CoinGecko, the last part of the address of a coin on its site, separated by commas |
| `currency` | `usd` | The currency of the prices |

Each entry of `coins` is trimmed and made lowercase, an empty one and one written twice are dropped, and only lowercase letters, digits, `.`, `_` and `-` are kept as an identifier, 64 characters at most, never starting or ending with a mark; any other entry is left out and the panel says so with the first such entry, made plain, and how many more. Ten coins at most are read, the first ten; the panel says when there were more. An identifier CoinGecko does not know is a row that says `Not found on CoinGecko`. The currency must be one of those CoinGecko lists at `/simple/supported_vs_currencies` as its documentation shows them on 2 December 2026, fiat, crypto and metals; any other value is shown made plain in a chip that says the prices are in `USD` instead.

## What it reads

Nothing on the Mac. Of the answer of CoinGecko it keeps, for each coin it asked for, `id`, `symbol`, `name`, `current_price` and `price_change_percentage_24h`, and nothing else; an entry of a coin it did not ask for, and a second entry of one it did, are ignored. A symbol and a name are text written by others, so they are shown in printable ASCII only, every other character a space, joined and cut, the symbol to 10 characters and in capitals, the name to 64; one with nothing left shows the identifier instead. A price is shown only when it is a number from 10^-12 up to 10^15, and a change only when it is above −100 % and at most 1 000 000 %; anything else, a negative, a string, `null` or a number past those, is left out: `No price` for a price, nothing for a change.

An answer that is not a list, or is past 1 MiB, is `Unreadable`; a 429 is `Rate limited`; any other status than 200, a redirect included, or a request that fails or runs out of the time of its call, is `Unreachable`.

## What it sends, and to whom

One `GET` per look, with the header `accept: application/json` and nothing else of its own:

`https://api.coingecko.com/api/v3/coins/markets?vs_currency=<currency>&ids=<identifiers>`

`<currency>` is one of the list above and `<identifiers>` the checked identifiers joined by commas, so nothing typed in a setting can change the host, the path or another part of the query. CoinGecko sees the coins and the currency chosen, the address of the Mac and the user agent of Blossom, `blossom-plugin`, as for any request.

## The source of the data

CoinGecko, chosen among the public APIs that ask for no key on 2 December 2026:

| Candidate | Why not, or why |
|---|---|
| CoinGecko, `/coins/markets` | No key, every coin of the list in one `GET`, with its symbol, name, price and change over 24 hours, in more than 60 currencies; identifiers people read, `bitcoin` |
| Coinbase Exchange, `/products/<id>/stats` | No key and about 10 requests a second, but one request per coin, no name, and only the quotes Coinbase trades |
| CoinCap | Its version 3 asks for a key |
| Kraken, `/0/public/Ticker` | Several pairs in one request, but pairs of its own, `XBTUSD`, no name, and the open of the day in UTC rather than 24 hours |

What CoinGecko says, read on 2 December 2026:

- [Keyless Public API](https://docs.coingecko.com/docs/keyless-public-api): the base `https://api.coingecko.com/api/v3`, `/coins/markets` among the endpoints without a key, about 5 calls a minute shared by the address of the Mac, changing with the load of its servers, and "not recommended for production environments" or for "scheduled polling"; the answer to more is a 429. Every request counts, a failed one too.
- [Coins List with Market Data](https://docs.coingecko.com/reference/coins-markets): up to 250 identifiers in `ids`, and the fields above. The recorded answer of the tests is written by hand from the example of that page.
- [Attribution Guide](https://brand.coingecko.com/resources/attribution-guide): data shown from the API without a key must say where it comes from, close to the data, with one of their sentences. The panel says `Data provided by CoinGecko` in its subtitle, above the rows. The guide also asks for a link to `coingecko.com` with the logo; a link of a plugin may only lead to a host it was granted, and this one asks for `api.coingecko.com` only, so there is none.
- [API Terms](https://www.coingecko.com/en/api_terms), latest version 5 September 2025: the attribution, no use past the limits, the data for general information and not advice, and storage discouraged, refreshed at least every 24 hours when kept. The plugin keeps an answer in memory for one minute and nothing on disk.

## Limits

One request a look, and a look at most once a minute: it keeps the last answer read, with the time `now` of the host told and the settings it was read with, and answers from it for 60 seconds. Peek asks an indicator about once a minute while it is open, so it asks CoinGecko about once a minute at most, within the 5 a minute of the keyless API; the panel opened within that minute shows the same answer. A 429 stops it for five minutes, with no retry: the indicator says `Rate limited` and nothing is sent until then. A change of a setting, or a time before the one kept, reads again. A failed answer is not kept. Ten coins at most, so the panel has ten rows and a chip for each note at most. The work of a call is that one request and an answer of 1 MiB at most.

## What it does not do

It is not financial advice: it shows what CoinGecko answers, which may be late, rounded or wrong. It does not trade, sign in, follow a wallet or a portfolio, alert, or keep anything on disk; what it keeps in memory is lost whenever Blossom loads it again.

## Build, test and install

```sh
bun run build
bun run test
```

Run them in this folder. `build` bundles `source/index.ts` into `build/coins.js`. `test` builds it, runs its own tests, `tests/price.ts` and `tests/coins.ts`, with `bun test`, and runs the battery every plugin passes through the real host. Its own tests call the plugin as the host calls it, the four exports and their JSON, with a stand-in for the host in `tests/host.ts` that answers from `fixtures/markets.json` and from hostile answers written in the tests: names and symbols that reorder, hide or break text, of 5 000 characters, of other types; prices negative, zero, of text, past 10^15 or below 10^-12, an exponent that reads as infinity; changes past their bounds; answers broken, empty, of the wrong shape, past 1 MiB, redirected, limited and down; and a list typed loosely, too long or empty, and a currency it does not know. None reaches the network, and the clock is the `now` the test gives.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `build/coins.js`. It is added as `coins`, on, with its network off.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Coins` and `Needs the network`.
2. Turn on its network and hover the ear a minute later: the chip says `BTC`, the price of Bitcoin in dollars and its change, close to what `coingecko.com/en/coins/bitcoin` shows.
3. Open the command bar, type `coins` and pick "Open its panel": three rows, Bitcoin, Ethereum and Solana, each with its price, its change with an arrow and the icon of its state, and `Data provided by CoinGecko` above them.
4. Set `coins` to `solana, nocoin, Solana, bit coin` and `currency` to `eur`, and open the panel again: Solana in euros, a row `nocoin` that was not found, and a chip that says `bit coin` was left out. Set `currency` to `xyz`: a chip says it is shown in `USD`.
5. Turn the network off and open the panel: it says to turn it on.
