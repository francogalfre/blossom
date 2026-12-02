# Weather

A Blossom plugin, written in TypeScript and run as JavaScript, that shows the weather of the city the user types in its settings: now, today and the next three days, from the public API of Open-Meteo. It needs no key and no account, never guesses where the Mac is, and reads nothing on the Mac.

| Contribution | What it shows |
|---|---|
| Indicator | `Weather` and the temperature now with the state in a word, such as `4° Rain`; or `Choose a city`, `Not a city name`, `City name too long`, `Needs the network`, `City not found`, `Rate limited`, `Unreachable`, `Unreadable`, `No reading` |
| Panel | The place it found, such as `Berlin, Germany`; rows for now, the temperature it feels like and the wind, and today with its high and low; a meter of the chance of precipitation today; chips of sunrise and sunset; a row for each of the next three days with its state, high, low and chance of precipitation; the link `Weather data by Open-Meteo.com`; and a chip `Location data by GeoNames` |

It has no command: its panel reads again when it opens, within the limits below.

The state is the weather code of the World Meteorological Organization that Open-Meteo answers: in a word in the indicator, `Clear`, `Partly cloudy`, `Overcast`, `Fog`, `Drizzle`, `Rain`, `Freezing rain`, `Snow`, `Showers` or `Storm`, and in the words of the documentation of Open-Meteo in the panel, such as `Slight rain` or `Thunderstorm with slight hail`. A code it does not know is said as `Unknown conditions` in the panel and left out of the indicator, which then shows the temperature alone. Temperatures are whole degrees, `°` in the indicator and `°C` or `°F` in the panel; the wind is in km/h with celsius and in mph with fahrenheit. Sunrise and sunset are in the local time of the city.

## What it asks for

The network, with three hosts:

| Host | Why |
|---|---|
| `geocoding-api.open-meteo.com` | To find the city typed in its settings: its name, its country and its coordinates |
| `api.open-meteo.com` | To read the forecast at those coordinates |
| `open-meteo.com` | Only for the link of the attribution Open-Meteo asks for, which a plugin may only show for a host it was granted; it is never asked for anything |

Until the network is turned on in the Plugins pane of settings it reaches nothing: the indicator says `Needs the network` and the panel says to turn it on. It asks for no file, no folder and no token.

It has two settings:

| Setting | Default | Holds |
|---|---|---|
| `city` | empty | The name of a city, and if needed a country or a region after a comma, such as `Paris, France` |
| `unit` | `celsius` | `celsius` or `fahrenheit` |

Without a city it says `Choose a city` and sends nothing: it never guesses the place from the address of the Mac or anything else. The city is trimmed, its spaces joined and its letters composed; it must be 2 to 64 characters of letters of any script, digits, spaces and `.`, `,`, `'`, `’` and `-`, and start with a letter or a digit. Anything else asks nothing and says `Not a city name`, or `City name too long` past 64. A unit other than the two is shown in celsius, and a chip says so with what was typed, made plain.

## What it reads

Nothing on the Mac. Of the answer of the geocoding API it keeps, from the first result, `name`, `country`, `latitude` and `longitude`, and nothing else. Of the forecast it keeps `temperature_2m`, `apparent_temperature`, `weather_code` and `wind_speed_10m` of `current`, and of `daily` the first four days of `time`, `weather_code`, `temperature_2m_max`, `temperature_2m_min`, `precipitation_probability_max`, `sunrise` and `sunset`.

The name and the country are text written by others, so they are shown with only printable ASCII and the accented Latin letters from `À` to `ɏ`, every other character a space, joined, and cut to 60 characters each; a name with nothing left shows the coordinates instead, and a country with nothing left, or the same as the name, is left out. A temperature is shown only from −100 to 70 °C, or −148 to 158 °F; a wind from 0 to 500 km/h, or 311 mph; a chance of precipitation from 0 to 100 %; a date only when it is a real day; a time only as `hh:mm`. Anything else, a string, `null`, a number past those, is left out, and a row or a block with nothing left is not shown.

A coordinate out of range, or an answer that is not an object or past 1 MiB, is `Unreadable`, and so is a forecast with nothing in it to show; a geocoding answer without results is `City not found`; a 429 is `Rate limited`; any other status than 200, a 400 or a redirect included, or a request that fails or runs out of the time of its call, is `Unreachable`.

## What it sends, and to whom

At most two `GET`s a look, each with the header `accept: application/json` and nothing else of its own:

- `https://geocoding-api.open-meteo.com/v1/search?name=<city>&count=1&language=en&format=json`, once for each city typed, while the module stays loaded.
- `https://api.open-meteo.com/v1/forecast?latitude=<latitude>&longitude=<longitude>&current=…&daily=…&timezone=auto&forecast_days=4&temperature_unit=<unit>&wind_speed_unit=<kmh or mph>`, with the coordinates the first answered, to four decimals.

`<city>` is the checked city, encoded, so nothing typed in a setting can change the host, the path or another part of the query. Open-Meteo sees the city typed, its coordinates, the address of the Mac and the user agent of Blossom, `blossom-plugin`, as for any request.

## The source of the data

Open-Meteo, which answers without a key for use that is not commercial. What it says, read on 2 December 2026:

- [Weather Forecast API](https://open-meteo.com/en/docs): the address `https://api.open-meteo.com/v1/forecast`, the variables above, `timezone=auto` for the time zone of the coordinates, `forecast_days` up to 16, `temperature_unit` and `wind_speed_unit`, times in ISO 8601 without seconds in the local time of the place, an error as a 400 with `{"error": true, "reason": …}`, and the table of weather codes the plugin names, 0 to 99, with 96 and 99 only from models that forecast hail. The recorded answer of the tests, `fixtures/forecast.json`, is written by hand in the shape that page describes.
- [Geocoding API](https://open-meteo.com/en/docs/geocoding-api): the address `https://geocoding-api.open-meteo.com/v1/search`, `name` with an optional country or region after a comma, no result under two characters, `count` up to 100, `language`, and the fields of a result. `fixtures/place.json` is its example for Berlin, whose country it writes `Deutschland` where the API with `language=en` answers `Germany`; the page does not show an answer without results, which is `{"generationtime_ms": …}` with no `results`, as read once with `curl`.
- [Terms](https://open-meteo.com/en/terms): free for use that is not commercial, as Creative Commons reads it, under 10 000 calls a day, 5 000 an hour and 600 a minute for each address and application; Open-Meteo may block an application that misuses it, without notice. The page names no status for the limit; the plugin reads a 429 as one.
- [Licence](https://open-meteo.com/en/licence): the data are under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), and a link to `open-meteo.com` must be next to where they are shown, such as `Weather data by Open-Meteo.com`; the places come from GeoNames, under CC BY. The panel has that link under the weather, and a chip `Location data by GeoNames`. The indicator has no room for either, and links only exist in a panel.

## Limits

It keeps the last reading with the time `now` of the host told, the city and the unit, and answers from it for 10 minutes; peek asks an indicator about once a minute while it is open, so it asks Open-Meteo for a forecast at most every 10 minutes, 144 times a day at most, far within the limits above. It keeps the place of the last city typed, found or not, so a city is looked up once, again only after Blossom loads the plugin anew, such as after a change of a setting. After a failure it sends nothing and shows the failure for 5 minutes, and after a 429 for 15, with no retry. A change of the city or the unit, or a time before the one kept, reads again. The work of a call is two requests at most, each with an answer of 1 MiB at most, of which it reads four days.

## What it does not do

It does not find where the Mac is: no location, no address, no guess from the network. It does not alert, warn of severe weather, show hours, radar or air quality, or keep anything on disk; what it keeps in memory is lost whenever Blossom loads it again. It shows what Open-Meteo answers, which is a forecast and may be wrong.

## Build, test and install

```sh
bun run build
bun run test
```

Run them in this folder. `build` bundles `source/index.ts` into `build/weather.js`. `test` builds it, runs its own tests, `tests/weather.ts`, with `bun test`, and runs the battery every plugin passes through the real host. Its own tests call the plugin as the host calls it, the four exports and their JSON, with a stand-in for the host in `tests/host.ts` that answers from `fixtures/place.json`, `fixtures/forecast.json` and hostile answers written in the tests: names that reorder, hide or break text, of other scripts, of 5 000 characters, of other types; temperatures, winds and chances past their bounds, of text or `null`, an exponent that reads as infinity; dates and times that do not exist; codes it does not know; coordinates out of range; answers broken, empty, nested deep, of the wrong shape, past 1 MiB, redirected, limited and down; and cities empty, of one letter, of 300 characters, with control characters, marks that reorder or hide, emoji, a path or a query. None reaches the network, and the clock is the `now` the test gives.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `build/weather.js`. It is added as `weather`, on, with its network off.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Weather` and `Choose a city`.
2. Type `Berlin` in its City setting and hover the ear: the chip says `Needs the network`.
3. Turn on its network and hover the ear again: the chip says the temperature in Berlin and a word, such as `4° Rain`, close to what `open-meteo.com` shows for Berlin.
4. Open the command bar, type `weather` and pick "Open its panel": `Berlin, Germany`, the rows of now and today, the meter, sunrise and sunset, three days, the link `Weather data by Open-Meteo.com`, which opens `https://open-meteo.com/`, and the chip of GeoNames.
5. Set Unit to `fahrenheit` and open the panel again: degrees in `°F` and the wind in mph. Set it to `kelvin`: a chip says it is shown in celsius.
6. Set City to `Zzqxv`: `City not found`. Set it to `<b>`: `Not a city name`, and nothing is sent.
7. Turn the network off and open the panel: it says to turn it on.
