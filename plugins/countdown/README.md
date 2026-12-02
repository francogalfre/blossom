# Countdown

A Blossom plugin, written in TypeScript and run as JavaScript, that shows how long is left until a date the user sets, such as a launch, or how long ago it passed. It asks for no permission: it reaches no host and no file.

| Contribution | What it shows |
|---|---|
| Indicator | The name of its setting as the label and how long is left as the value, so the chip reads `Launch in 18 days`; on the last day `Launch in 5 h 12 min`; then `Launch is now`, `Launch is today` for a date without a time, and `Launch was 2 days ago`. Or `No date set`, `Date unreadable`, `Clock unavailable` |
| Panel | `Launch in 18 days` under the name; a row with the date written whole, such as `Sunday 20 December 2026, 15:00`, the zone it is read in, `Ahead` or `Reached` and the state pending or completed; and a row `Left` or `Since` with the days, hours and minutes, such as `17 days, 8 hours, 46 minutes` |

It has no command. It never shows seconds: peek asks its indicator about once a minute.

**How it counts.** More than a day ahead, it counts the days of the calendar of the Mac between today and the date, so a date of next week reads the same all day; within the last 24 hours, it counts hours and minutes, rounded up, so it says `in 1 min` until the moment comes. From that moment to a minute after it says `is now`; a date without a time is the start of its day, and says `is today` all that day. After, it counts hours and minutes rounded down within 24 hours, then days of the calendar. The row of the panel says the same with `Ahead` and `Reached` as with its state, so the color is never the only sign.

## What it asks for

Nothing: no host, no file, no folder, no token. It reads the time through `now`, which every plugin has, and its settings.

It has two settings:

| Setting | Default | Holds |
|---|---|---|
| `name` | `Launch` | What happens on that date |
| `date` | empty | The date, with a time if you like |

The date is written `2026-12-20`, `2026-12-20T15:00` or `2026-12-20T15:00:30`, with a `T` or a space, and may end in `Z` or an offset such as `+01:00` or `-05:30`, 14 hours at most. A date that does not exist, such as `2026-02-30`, a year before 1000, an hour past 23, a minute or a second past 59, or anything else, is `Date unreadable`, and the panel shows what was typed, made plain, and how to write it. An empty date is `No date set`.

**The zone.** A date with `Z` or an offset is read in that zone, and the panel says `UTC+1, as written`. A date without one is read in the local time of the Mac, with the offset the host tells through `now` at that call, and the panel says `In the local time of this Mac, UTC-3`, or `From the start of the day, local time of this Mac, UTC-3` for a date without a time. That offset is the one of today: if summer time starts or ends on the Mac between today and the date, the count is an hour off until that change, and right from then on, since it is read again at every call. It is never read in UTC without saying so.

The name is shown with accents taken off and only printable ASCII kept, every other character a space, cut to 32 characters in the chip and 64 in the panel; a name with nothing left shows `Countdown`.

## What it reads

Nothing on the Mac: only its two settings and the time of the host.

## What it sends, and to whom

Nothing, to no one.

## Limits

Each call parses one line of 256 characters at most and does a few sums; it keeps nothing between calls. Days are counted up to the year 9999 and back to the year 1000.

## What it does not do

It does not notify, ring or act when the date comes: a plugin never acts by itself. It counts one date, not several; it does not repeat yearly, and it does not know the time zone rules of a date, only its offset.

## Build, test and install

```sh
bun run build
bun run test
```

Run them in this folder. `build` bundles `source/index.ts` into `build/countdown.js`. `test` builds it, runs its own tests, `tests/countdown.ts`, with `bun test`, and runs the battery every plugin passes through the real host. Its own tests call the plugin as the host calls it, the four exports and their JSON, with a stand-in for the host in `tests/host.ts` that gives the `now` the test chooses and the settings it types, and checks that nothing reaches the network or files: dates ahead, on their last day, reached, with and without a time and a zone, a change of the offset of the Mac, leap days, the first second of 1970 and of 2100, the years 1000 and 9999; dates impossible, malformed, of 256 characters, with characters that reorder or hide; names that reorder, hide or run long; and a clock that cannot be read.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `build/countdown.js`. It is added as `countdown`, on, with no switch to turn on.

## Trying it by hand

1. Add the plugin: the pane shows no capability, only its two settings. Hover the ear: the chip says `Launch` and `No date set`.
2. Type a date about two weeks ahead in Date, such as `2026-12-20`, and hover the ear again: the chip says `Launch in` and the days left as a calendar counts them.
3. Open the command bar, type `countdown` and pick "Open its panel": the date written whole with its weekday, `From the start of the day, local time of this Mac` and its offset, and the days, hours and minutes left.
4. Type a time a few minutes ahead today, such as `2026-12-02T16:05`: the chip says `in` and the minutes left; wait for it to pass: `is now`, then `was 1 min ago`.
5. Type `2026-02-30`: the chip says `Date unreadable`, and the panel how to write it. Type `Product launch` in Name: the chip takes that label.
