# Focus

A Blossom plugin, written in TypeScript and run as JavaScript, that keeps a focus timer of pomodoros: a focus of 25 minutes, a break of 5, and a long break of 15 after every fourth focus. Blossom draws the time left and counts it down by itself, and when a focus or a break ends the plugin says so in an alert of its own. It reaches no file and no host. It speaks version 2 of the plugin contract, so a Blossom from before alerts refuses it and says which version it speaks.

| Contribution | What it shows |
|---|---|
| Indicator | The segment and the time left, which Blossom counts down: `Focus 18:42`, `Break 4:10`, `Long break 14:59`; `Focus Ready` before the first start, `Focus Alerts off` then without its alerts, `Focus Paused 12:03`, and `Break Waiting to start` when the next waits for Start; `Ending` for the moment between the end of a segment and the next look |
| Commands | Start, Pause, Resume, Reset and Skip to the next, the break from a focus and a focus from a break |
| Panel | The segment with its timer, which pomodoro it is, `Pomodoro 2 of 4`, and when it ends; the pomodoros of today and how many focuses are left before the long break; the buttons that fit the moment; a chip for each setting it could not read, and one when its alerts are off |
| Alert | At the end of a focus, `Focus is over.` and `Take 5 minutes.`; at the end of a break, `Break is over.` and `Back to focus.`; with `Start it when you are ready.` after them when the next segment waits |

At the end of a segment it goes on to the next by itself, or waits for Start, as its setting says. A pomodoro is a focus that ran to its end; a focus skipped or reset is not counted. The pomodoros are counted by the local day of the Mac in which each ended, and start again at 0 the next day.

## What it asks for

Alerts, and nothing else: no host, no file, no folder, no token. Until the user turns on "Alerts" for it in the Plugins pane of settings the timer still runs and Blossom still draws it, but nothing tells the user when a segment ends: the indicator says `Alerts off` before the first start, and the panel says `Alerts are off, so it cannot tell you when a focus or a break ends`. With them, it asks Blossom for one alarm at the end of the segment that runs, and clears it when nothing runs.

It has four settings:

| Setting | Default | Holds |
|---|---|---|
| `focus` | `25` | Minutes of a focus, a whole number from 1 to 240 |
| `break` | `5` | Minutes of a break, from 1 to 60 |
| `long` | `15` | Minutes of the long break after every fourth focus, from 1 to 120 |
| `continues` | `yes` | `yes` to start the next segment by itself, `no` to wait for Start |

A value that is not one of these, `0`, `five`, `500`, `maybe`, is not used: the default is, and the panel says so in a chip.

## What it reads

Nothing on the Mac. It reads the time of the Mac, `now` of the host, its settings, and the text it keeps.

**What it keeps.** One line of JSON, under 200 bytes, that Blossom keeps for it in `state.json` and deletes when the plugin is removed: the segment, `focus`, `break` or `long`; whether it is idle, running, paused or waiting; the moment the running segment ends or the seconds a paused one has left; how many focuses since the last long break; the local day and the pomodoros of that day; and the segment that ended and was not said yet. So the timer, the count of the day and the next alert outlive a restart of Blossom. A text it cannot read, broken JSON, a field of another type or out of its range, a running segment that would end more than 240 minutes from now, is dropped and it starts again from `Ready`, never failing.

## What it sends, and to whom

Nothing leaves the Mac. It asks Blossom for one alarm at a time, at the moment the running segment ends, and gives Blossom the text above to keep.

## Limits

Each call does the same small work: it reads the clock, its settings and its text, settles the segment that ended, writes its text back only when it changed, and sets or clears the alarm. A segment that ended while Blossom was closed is settled when the plugin is next asked, and Blossom asks it once at start when its alarm passed meanwhile: with `continues` on, the next segment counts from the end of the last one, and when that one has ended too it waits for Start instead of counting segments nobody saw; the alert says only the last end.

Blossom wakes it at most 12 times an hour and shows at most 6 of its alerts an hour, and an alarm must be at least a minute ahead: a segment resumed with less than a minute left still ends on time in the panel and the indicator, and its alert comes up to a minute late.

## Build, test and install

```sh
bun run build
bun run test
```

Run them in this folder. `build` bundles `source/index.ts` into `build/focus.js`. `test` builds it, runs its own tests, `tests/focus.ts`, with `bun test`, and runs the battery every plugin passes through the real host. Its own tests call the plugin as the host calls it, with a stand-in for the host in `tests/host.ts` that keeps its text and its alarm and refuses an alarm sooner than a minute or later than a day, and without the alerts: a focus to its end, the break after it, a long break after the fourth focus, a pause with ten seconds left, skip and reset, waiting for Start, a restart before and after the end, the day changing in another time zone, settings it cannot read, and kept texts broken on purpose.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `build/focus.js`. It is added as `focus`, on, with its alerts off.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Focus Alerts off`. Turn on "Alerts" for Focus in the Plugins pane: it says `Focus Ready`.
2. In its settings, set `focus` to `1` and `break` to `1`. Open the command bar, type `focus` and pick "Start": the chip counts down from `1:00`.
3. Wait a minute: an alert of Focus says `Focus is over.` and `Take 1 minute.`, and the chip counts the break down.
4. Pick "Pause", then "Resume": the time left is kept. Pick "Reset": the chip says `Focus Ready` again.
5. Start a focus, quit Blossom and open it again before the minute ends: the chip still counts down; after the minute the alert still comes.
