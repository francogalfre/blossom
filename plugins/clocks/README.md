# Clocks

A Blossom plugin, written in TypeScript and run as JavaScript, that shows the time in a few cities the user chooses, with summer time counted, using the time zones the public API of Open-Meteo gives for them. It sends no credential and reads nothing on the Mac.

| Contribution | What it shows |
|---|---|
| Indicator | `Clocks` and the first city of its list that was found, with its time, such as `Tokyo 03:14`, or only the time when the name and the time do not fit in 32 characters; or `Needs the network`, `Looking up`, `Rate limited`, `Unreachable`, `Unreadable`, `No cities chosen`, `No city found`, `Clock unavailable` |
| Panel | `Here 15:14, UTC-3`, the time of the Mac and its offset from UTC; a row per city, in the order of its list: its name, its country, its time zone and how far ahead or behind the Mac it is, such as `Japan, Asia/Tokyo, 12 hours ahead`, and its time, with `+1 day` or `-1 day` when its date is not the date of the Mac; a chip for each failure and each part of the setting it left out; and two links, to Open-Meteo and to its licence |

It has no command: its panel looks again when it opens, within the limits below. It never shows seconds: peek asks its indicator about once a minute.

The difference is from the local time of the Mac, which the host tells with every call through `now`, summer time of the Mac counted, so it is never a guess from UTC. A row that has no time says why in words, `Looking up` with the state pending or the failure with the state failed, so the icon is never the only sign.

## How it knows the time of a city

The engine of JavaScript Blossom brings, QuickJS-NG of `quickjs-wasi` 3.7.0, has no `Intl`: `typeof Intl` is `undefined` there, and `toLocaleString` ignores `timeZone` and writes the time of the Mac. Without a database of time zones in the plugin, which would go stale and which this plugin does not carry, the offset of a city from UTC on a given day cannot be computed inside it. So it asks Open-Meteo:

1. **Where the city is.** The geocoding API answers a name with the coordinates of the most relevant place of that name, the first of its results.
2. **Its offset now.** The forecast API, given those coordinates and `timezone=auto`, resolves the time zone from them and answers its name and `utc_offset_seconds`, the offset in force at the moment of the request, summer time counted. One request carries every city: the API takes coordinates separated by commas and answers a list in the same order.
3. **The time.** The plugin adds that offset to the `now` of the host for each call, so the minutes move on their own between two requests.

An offset is asked again once it is three hours old, at the next look, so a change of summer time shows within three hours of it, the same day; until then the time of that city is an hour off. When that request fails the offsets read before are kept until they are six hours old, with a chip that says why; after that the row shows no time. Without the network, before an answer, or with an answer it cannot read, it shows no time for that city, never one made up.

## What it asks for

The network, with exactly three hosts, all of Open-Meteo:

| Host | Why |
|---|---|
| `geocoding-api.open-meteo.com` | To find where each city is |
| `api.open-meteo.com` | To read the time zone and the offset of those places |
| `open-meteo.com` | Only for the two links of the attribution, which a plugin may show only for a host it was granted; nothing is requested from it |

Until its network is turned on in the Plugins pane of settings it reaches nothing: the indicator says `Needs the network` and the panel says to turn it on. It asks for no file, no folder and no token.

It has one setting:

| Setting | Default | Holds |
|---|---|---|
| `cities` | `Tokyo, London, New York` | City names, separated by commas, six at most |

Each entry is trimmed, its runs of spaces made one, and kept only when it has 2 to 64 characters, all letters of any script, combining marks, digits, spaces, `.`, `'`, `(`, `)` or `-`; an entry written twice, in any case, is kept once. Any other entry is left out, and the panel says so with the first one, made plain, and how many more. Six cities at most are shown, the first six; the panel says when there were more. A name Open-Meteo does not find is left out too, named in a chip, `Not found, ignored: Qwxzv`. A name that several places share is the one Open-Meteo lists first, usually the largest: `Paris` is the one in France.

## What it reads

Nothing on the Mac. Of the geocoding answer it keeps, for the first result only, `name`, `country`, `latitude` and `longitude`; of the forecast answer, for each place, `utc_offset_seconds` and `timezone`; nothing else.

A name and a country are text written by others: accents are taken off their letters, then only printable ASCII is kept, every other character a space, joined and cut, the name to 64 characters and the country to 40. A name with nothing left shows the name typed, made plain the same way. A time zone is shown only when it reads like one, letters, digits, `_`, `+` and `-` in up to three parts separated by `/`, 40 characters at most. A latitude must be a number from −90 to 90 and a longitude from −180 to 180. An offset must be a whole number of minutes, in seconds, of 14 hours at most either way; the plugin uses the offset and nothing else of the forecast.

A geocoding answer without `results`, or with an empty list, is a city not found; any other shape, or a forecast answer that is not one entry per place asked, or a value outside those bounds, is `Unreadable`, as is an answer past 1 MiB. A 429 is `Rate limited`; any other status than 200, a redirect or a 400 of Open-Meteo included, or a request that fails or runs out of the time of its call, is `Unreachable`.

## What it sends, and to whom

`GET` requests with the header `accept: application/json` and nothing else of its own:

- `https://geocoding-api.open-meteo.com/v1/search?name=<city>&count=1&language=en&format=json`, once for each city, with the name as typed and checked above, percent-encoded, so nothing typed can change the host, the path or another part of the query.
- `https://api.open-meteo.com/v1/forecast?latitude=<latitudes>&longitude=<longitudes>&timezone=auto&forecast_days=1`, with the coordinates of the cities found, four decimals each, separated by commas.

Open-Meteo sees the cities chosen, where they are, the address of the Mac and the user agent of Blossom, `blossom-plugin`, as for any request.

## The source of the data

What Open-Meteo says, read on 2 December 2026:

- [Geocoding API](https://open-meteo.com/en/docs/geocoding-api): `https://geocoding-api.open-meteo.com/v1/search` with `name`, `count` up to 100, `language` and `format`; a name of one character finds nothing, two characters match exactly and three or more by prefix; each result has `name`, `latitude`, `longitude`, `timezone`, `country` and more; errors are a 400 with `error` and `reason`; "Location data based on GeoNames".
- [Weather Forecast API](https://open-meteo.com/en/docs): `https://api.open-meteo.com/v1/forecast`; "Multiple coordinates can be comma separated", and the answer is then a list; with `timezone=auto` the zone is resolved from the coordinates; `utc_offset_seconds` is the offset "resolved at request time and fixed throughout the response", which is why the plugin asks again; `forecast_days` from 0 to 16. A request without variables answers only the place and its zone, as the fixtures show.
- [Terms](https://open-meteo.com/en/terms) and [Pricing](https://open-meteo.com/en/pricing): no key for non-commercial use, less than 10 000 calls a day, 5 000 an hour and 600 a minute, a call being usually one request.
- [Licence](https://open-meteo.com/en/licence): the data of the API under CC BY 4.0, with credit, a link to the licence and a link "next to any location Open-Meteo data are displayed"; the location database from GeoNames, under CC BY. The panel shows `Time zones by Open-Meteo.com`, linking to `open-meteo.com`, and `Open-Meteo data under CC BY 4.0, locations from GeoNames`, linking to its licence page, once a time zone was read. The plugin changes the data only by adding the offset to the time of the Mac and making names plain.

The fixtures of the tests are written by hand in the shape of the answers the two APIs gave on that date, with `curl`, for Tokyo, London and New York.

## Limits

Three requests a look at most, within the two seconds of a call: two cities looked up, then one request for the offsets of every city found. A list of six is therefore found over three looks, and the cities not looked up yet say `Looking up` meanwhile. A city whose request failed is looked up again after the others, so it never holds them back; only `Needs the network` and a 429 stop the other requests of the look. What a look found, a place or a name not found, is kept while the module stays loaded and not asked again; Blossom loads it again after a change of the setting or of its grant, and after a failure, and it starts over. The offsets are asked again when they are three hours old, or when the time of the Mac goes back; in between a look sends nothing. A 429 stops it for five minutes, with no retry. So it sends a few requests when it starts and then one every three hours while peek opens, far within the limits of Open-Meteo. The work of a call is those requests and answers of 1 MiB at most.

## What it does not do

It does not keep a database of time zones, predict the next change of summer time, convert a time the user types, set an alarm or keep anything on disk; what it keeps in memory is lost whenever Blossom loads it again. It does not let the user pick among places of the same name. Between a change of summer time in a city and the next request, three hours at most, that city is an hour off.

## Build, test and install

```sh
bun run build
bun run test
```

Run them in this folder. `build` bundles `source/index.ts` into `build/clocks.js`. `test` builds it, runs its own tests, `tests/time.ts` and `tests/clocks.ts`, with `bun test`, and runs the battery every plugin passes through the real host. Its own tests call the plugin as the host calls it, the four exports and their JSON, with a stand-in for the host in `tests/host.ts` that gives the `now` the test chooses and answers from `fixtures/` and from hostile answers written in the tests: names and countries that reorder, hide or run long; places and offsets of the wrong type, out of bounds or of the wrong count; a change of summer time between two requests; answers broken, empty, past 1 MiB, refused, limited, redirected and down; a clock that goes back or cannot be read; and a list typed loosely, too long, empty, outside ASCII or naming no city. None reaches the network.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `build/clocks.js`. It is added as `clocks`, on, with its network off.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Clocks` and `Needs the network`.
2. Turn on its network and hover the ear again: the chip says `Tokyo` and the time in Tokyo, as `time.is/Tokyo` shows it.
3. Open the command bar, type `clocks` and pick "Open its panel": the time of the Mac and its offset, then Tokyo, London and New York with their time. Each row says how far ahead or behind the Mac it is, and `+1 day` where it is already tomorrow. The two links open the pages of Open-Meteo.
4. Set `cities` to `Kathmandu, Qwxzv, x, kathmandu` and open the panel: Kathmandu with a difference in hours and 45 minutes, and chips that say `Qwxzv` was not found and `x` was ignored.
5. Turn the network off and open the panel: it says to turn it on, and no row has a time.
