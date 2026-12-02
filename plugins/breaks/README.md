# Breaks

A Blossom plugin, written in TypeScript and run as JavaScript, that reminds the user every 50 minutes to stand up or to rest the eyes, in turn, and only within the working hours the user sets. Blossom draws the time left to the next break and counts it down by itself, and the reminder is an alert of the plugin. It reaches no file and no host. It speaks version 2 of the plugin contract, so a Blossom from before alerts refuses it and says which version it speaks.

| Contribution | What it shows |
|---|---|
| Indicator | `Next break` and the time left, which Blossom counts down, `Next break 42:10`; `Next break Needs alerts` without its alerts; `Now` for the moment between the break and the next look |
| Commands | Snooze 10 minutes, and Skip the next break |
| Panel | The next break with its timer and its kind, `Stand up and stretch` or `Rest your eyes`; how often and within which hours, `Every 50 minutes, from 09:00 to 18:00`; the two commands as buttons; a chip when the next break is skipped, one for each setting it could not read, and one when its alerts are off |
| Alert | `Time to stand up.` and `Stand up, stretch and walk for a few minutes.`, then `Rest your eyes.` and `Look at something far away for 20 seconds.`, in turn |

The first break is an interval after the plugin is first asked, and each next one an interval after the last. A break that would fall outside the working hours falls an interval after they open next, in the local time of the Mac, so it never alerts at night or before work; when the hours are shorter than the interval, the one break of the day falls a minute before they close. Snoozing moves the next break ten minutes from now, within the hours. Skipping lets the next break pass without an alert, and the one after it comes an interval later. A change of the interval counts from the next break on.

## What it asks for

Alerts, and nothing else: no host, no file, no folder, no token. Until the user turns on "Alerts" for it in the Plugins pane of settings it cannot remind: the indicator says `Needs alerts` and the panel `Alerts are off, so it cannot remind you`, and the panel still shows when the next break would be. With them, it asks Blossom for one alarm, at the next break.

It has two settings:

| Setting | Default | Holds |
|---|---|---|
| `interval` | `50` | Minutes between breaks, a whole number from 1 to 240 |
| `hours` | `09:00-18:00` | The working hours, from and to in the local time of the Mac, `HH:MM-HH:MM` with the first before the second |

A value not written that way, `0`, `9-18`, `18:00-09:00`, is not used: the default is, and the panel says so in a chip. Hours that span midnight are not read.

## What it reads

Nothing on the Mac. It reads the time of the Mac, `now` of the host, with the offset of its time zone, its settings, and the text it keeps.

**What it keeps.** One line of JSON, under 100 bytes, that Blossom keeps for it in `state.json` and deletes when the plugin is removed: the moment of the next break, how many reminders it gave, to say the two kinds in turn, whether the next break is skipped, and whether a break came and was not said yet. So the schedule outlives a restart of Blossom. A text it cannot read, broken JSON, a field of another type, a next break outside the working hours or more than 32 hours away, is dropped and it schedules again from now, never failing.

## What it sends, and to whom

Nothing leaves the Mac. It asks Blossom for one alarm at a time, at the next break, and gives Blossom the text above to keep.

## Limits

Each call does the same small work: it reads the clock, its settings and its text, moves a break that came to the next one, writes its text back only when it changed, and sets the alarm. A break that came while Blossom was closed is said once when Blossom asks the plugin at start, if its alarm passed meanwhile, and the next one counts from then.

Blossom wakes it at most 12 times an hour and shows at most 6 of its alerts an hour, and an alarm must be at least a minute and at most a day ahead: with a short interval Blossom wakes it every five minutes at most and shows six reminders an hour at most, and a break more than a day away, an interval after hours that open more than a day from now, is asked for a day ahead and asked again then. It reads the hours in the offset the Mac has at each call, so a change of summer time moves them with the clock.

## Build, test and install

```sh
bun run build
bun run test
```

Run them in this folder. `build` bundles `source/index.ts` into `build/breaks.js`. `test` builds it, runs its own tests, `tests/breaks.ts`, with `bun test`, and runs the battery every plugin passes through the real host. Its own tests call the plugin as the host calls it, with a stand-in for the host in `tests/host.ts` that keeps its text and its alarm and refuses an alarm sooner than a minute or later than a day, and without the alerts: the first break, the two kinds in turn, an indicator asked at the moment of a break, a skip and a snooze, the end of the working hours, another time zone, settings it cannot read, a restart past a break, and kept texts broken on purpose.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `build/breaks.js`. It is added as `breaks`, on, with its alerts off.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Next break Needs alerts`. Turn on "Alerts" for Breaks in the Plugins pane: the chip counts down 50 minutes.
2. In its settings, set `interval` to `1` and `hours` to hours that hold now. Open the command bar, type `breaks` and pick "Snooze 10 minutes", then wait: within about two minutes an alert of Breaks says `Time to stand up.`.
3. Pick "Skip the next break": the panel says `The next break is skipped`, and the next minute passes without an alert; the one after says `Rest your eyes.`.
4. Set `hours` to hours that ended today: the chip counts down to an interval after they open tomorrow.
